//! Resolved render-time settings.

use std::io;

use anstyle::RgbColor;

use super::{
  color_scale::ColorScale,
  options::{Border, ColorMode, ColumnBig, ThemeMode},
};
use crate::util::read_bool_env;

//
// resolved options, including defaults and no more Auto
//

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resolved {
  pub bigs: Vec<(String, ColumnBig)>,
  pub border: Border,
  pub color: ColorMode,
  pub color_scales: Vec<(String, ColorScale)>,
  pub digits: usize,
  pub footer: Option<String>,
  pub row_numbers: bool,
  pub sigs: Option<usize>,
  pub termbg: Option<RgbColor>,
  pub theme: ResolvedTheme,
  pub title: Option<String>,
  pub vanilla: bool,
  pub width: ResolvedWidth,
  pub zebra: bool,
}

impl Resolved {
  //
  // column option lookup
  //

  pub fn column_big(&self, name: &str) -> ColumnBig {
    self.bigs.iter().rev().find(|(n, _)| matches_header(n, name)).map(|(_, big)| *big).unwrap_or(ColumnBig::Normal)
  }

  pub fn color_scale(&self, name: &str) -> Option<ColorScale> {
    self.color_scales.iter().rev().find(|(n, _)| matches_header(n, name)).map(|(_, scale)| *scale)
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedTheme {
  Dark,
  Light,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedWidth {
  Fixed(usize),
  Header,
  Natural,
}

//
// helpers
//

fn matches_header(name: &str, header: &str) -> bool {
  name.eq_ignore_ascii_case(header)
}

// resolve `color` arg to either ON or OFF, considering FORCE_COLOR and NO_COLOR
pub(super) fn resolve_color(color: Option<ColorMode>) -> ColorMode {
  let cc = color_choice_with_env(color, read_bool_env("FORCE_COLOR"), read_bool_env("NO_COLOR"));
  let autostream = anstream::AutoStream::new(io::stdout(), cc);
  let current = autostream.current_choice();
  let resolved = if current == anstream::ColorChoice::Never { ColorMode::Off } else { ColorMode::On };
  crate::verbose::log(format_args!(
    "Resolved.resolve_color requested={color:?} FORCE_COLOR={} NO_COLOR={} => {resolved:?}",
    read_bool_env("FORCE_COLOR"),
    read_bool_env("NO_COLOR")
  ));
  resolved
}

// Resolve our `color` to anstream auto/never/always. Note that both None and
// Auto honor the env variables, but None biases toward turning color on (as
// opposed to Auto). Tennis is all about color, that's like the whole purpose of
// the app/crate. Don't turn it off lightly.
//
fn color_choice_with_env(color: Option<ColorMode>, force_color: bool, no_color: bool) -> anstream::ColorChoice {
  match color {
    Some(ColorMode::On) => anstream::ColorChoice::Always,
    Some(ColorMode::Off) => anstream::ColorChoice::Never,
    None | Some(ColorMode::Auto) => {
      if force_color {
        // env wins with none/auto
        anstream::ColorChoice::Always
      } else if no_color {
        // env wins with none/auto
        anstream::ColorChoice::Never
      } else if color.is_none() {
        // None, turn on. We love color!
        anstream::ColorChoice::Always
      } else {
        // Auto, this looks at stdout tty and stuff
        anstream::ColorChoice::Auto
      }
    }
  }
}

pub(super) fn resolve_theme(color: ColorMode, theme: Option<ThemeMode>) -> (ResolvedTheme, Option<RgbColor>) {
  // Never run terminal theme detection when color is off; it can hang under
  // process managers and does not matter when ANSI will be stripped.
  let requested = theme.unwrap_or(ThemeMode::Auto);
  let resolved = match (color, requested) {
    (ColorMode::Off, _) => (ResolvedTheme::Dark, None),
    (ColorMode::On, ThemeMode::Auto) => terminal_theme(),
    (ColorMode::On, ThemeMode::Dark) => (ResolvedTheme::Dark, None),
    (ColorMode::On, ThemeMode::Light) => (ResolvedTheme::Light, None),
    (ColorMode::Auto, _) => unreachable!("color was resolved above"),
  };
  crate::verbose::log(format_args!("Resolved.resolve_theme color={color:?} requested={requested:?} => {resolved:?}"));
  resolved
}

fn terminal_theme() -> (ResolvedTheme, Option<RgbColor>) {
  #[cfg(not(test))]
  {
    use std::{io::IsTerminal, time::Duration};

    if !std::io::stdout().is_terminal() {
      wait_for_pager();
    }

    let mut options = terminal_colorsaurus::QueryOptions::default();
    options.timeout = Duration::from_millis(200);
    crate::verbose::log(format_args!("Resolved.colorsaurus() start"));
    let result = terminal_colorsaurus::color_palette(options);
    crate::verbose::log(format_args!("Resolved.colorsaurus() => {result:?}"));
    match result {
      Ok(palette) => {
        let theme = match palette.theme_mode() {
          terminal_colorsaurus::ThemeMode::Dark => ResolvedTheme::Dark,
          terminal_colorsaurus::ThemeMode::Light => ResolvedTheme::Light,
        };
        (theme, Some(palette.background.into()))
      }
      Err(_) => (ResolvedTheme::Dark, None),
    }
  }

  #[cfg(test)]
  {
    THEME_PROBE_COUNT.with(|count| count.set(count.get() + 1));
    // Simulate successful dark-background detection without probing the terminal.
    (ResolvedTheme::Dark, Some(RgbColor(0, 0, 0)))
  }
}

// Piped stdout often means a pager (less) is starting up on the same tty. Our
// probe briefly puts the tty in raw mode, and if the pager starts mid-probe it
// saves raw as "original" and leaves the terminal at -icanon -echo on exit.
// Pagers clear ICANON once they own the tty, so wait for that (or give up
// after 20ms, e.g. `| head` never touches the tty) and probe after.
#[cfg(all(unix, not(test)))]
fn wait_for_pager() {
  use std::{os::fd::AsRawFd, time::Duration};

  let Ok(tty) = std::fs::File::open("/dev/tty") else { return };
  let icanon = || {
    // zeroed, not uninit: on musl the kernel only fills a prefix of termios
    let mut termios = std::mem::MaybeUninit::<libc::termios>::zeroed();
    // SAFETY: termios is zeroed (valid for plain ints), tcgetattr fills it on success
    let ok = unsafe { libc::tcgetattr(tty.as_raw_fd(), termios.as_mut_ptr()) } == 0;
    ok && unsafe { termios.assume_init() }.c_lflag & libc::ICANON != 0
  };
  let start = std::time::Instant::now();
  for _ in 0..2 {
    if !icanon() {
      crate::verbose::log(format_args!("Resolved.wait_for_pager() => pager is up after {:?}", start.elapsed()));
      return;
    }
    std::thread::sleep(Duration::from_millis(10));
  }
  crate::verbose::log(format_args!("Resolved.wait_for_pager() => gave up"));
}

// no shared termios to race over on windows
#[cfg(all(not(unix), not(test)))]
fn wait_for_pager() {}

pub(super) fn terminal_width() -> usize {
  terminal_size::terminal_size().map_or(80, |(width, _)| width.0 as usize)
}

#[cfg(test)]
std::thread_local! {
  static THEME_PROBE_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{RenderOptions, WidthMode};

  fn reset_theme_probe_count() {
    THEME_PROBE_COUNT.with(|count| count.set(0));
  }

  fn theme_probe_count() -> usize {
    THEME_PROBE_COUNT.with(std::cell::Cell::get)
  }

  #[test]
  fn test_resolved_converts_auto_width_to_fixed_width() {
    let options = RenderOptions {
      color: Some(ColorMode::On),
      theme: Some(ThemeMode::Dark),
      width: WidthMode::Auto,
      ..RenderOptions::default()
    };

    let resolved = options.resolve();
    assert!(matches!(resolved.width, ResolvedWidth::Fixed(_)));
  }

  #[test]
  fn test_resolved_theme_dark() {
    let options =
      RenderOptions { color: Some(ColorMode::On), theme: Some(ThemeMode::Dark), ..RenderOptions::default() };
    let resolved = options.resolve();
    assert_eq!(ResolvedTheme::Dark, resolved.theme);
    assert_eq!(None, resolved.termbg);
  }

  #[test]
  fn test_resolved_theme_light() {
    let options =
      RenderOptions { color: Some(ColorMode::On), theme: Some(ThemeMode::Light), ..RenderOptions::default() };
    let resolved = options.resolve();
    assert_eq!(ResolvedTheme::Light, resolved.theme);
    assert_eq!(None, resolved.termbg);
  }

  #[test]
  fn test_resolved_uses_dark_when_color_is_off() {
    reset_theme_probe_count();
    let options =
      RenderOptions { color: Some(ColorMode::Off), theme: Some(ThemeMode::Auto), ..RenderOptions::default() };
    let resolved = options.resolve();

    assert_eq!(ColorMode::Off, resolved.color);
    assert_eq!(ResolvedTheme::Dark, resolved.theme);
    assert_eq!(None, resolved.termbg);
    assert_eq!(0, theme_probe_count());
  }

  #[test]
  fn test_resolved_probes_when_color_is_on_and_theme_is_auto() {
    reset_theme_probe_count();
    let options =
      RenderOptions { color: Some(ColorMode::On), theme: Some(ThemeMode::Auto), ..RenderOptions::default() };
    let resolved = options.resolve();

    assert_eq!(ColorMode::On, resolved.color);
    assert_eq!(ResolvedTheme::Dark, resolved.theme);
    assert!(!resolved.zebra);
    assert_eq!(Some(RgbColor(0, 0, 0)), resolved.termbg);
    assert_eq!(1, theme_probe_count());
  }

  #[test]
  fn test_color_choice_with_env() {
    assert_eq!(
      anstream::ColorChoice::Always,
      color_choice_with_env(None, true, false),
      "FORCE_COLOR should force default color on"
    );
    assert_eq!(
      anstream::ColorChoice::Never,
      color_choice_with_env(None, false, true),
      "NO_COLOR should disable default color"
    );
    assert_eq!(
      anstream::ColorChoice::Always,
      color_choice_with_env(Some(ColorMode::Auto), true, true),
      "FORCE_COLOR should win over NO_COLOR for auto"
    );
    assert_eq!(
      anstream::ColorChoice::Never,
      color_choice_with_env(Some(ColorMode::Off), true, false),
      "explicit off should stay off"
    );
  }
}
