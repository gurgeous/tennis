//! Formats columns - pretty prints numerics, extracts links, etc. also updates
//! col.natural since this is a great time to do it. Note that `natural` includes
//! header width and is always at least two chars wide. We never layout a col
//! less than two wide.

use super::layout::MIN_COL;
use crate::{ColumnType, Context, Value, util};

pub fn run(ctx: &mut Context<'_>) {
  // `natural` includes the header and is always at least `MIN_COL_WIDTH` (two).
  for col in &mut ctx.columns {
    col.natural = col.natural.max(util::display_width(&col.name)).max(MIN_COL);
  }

  for r in 0..ctx.nrows() {
    for c in 0..ctx.ncols() {
      // format cell, did anything change?
      if let Some(formatted) = format_cell(ctx, r, c) {
        ctx.grid.rows[r][c].set_text(formatted);
      }

      // bump column.natural if necessary
      let cell = &ctx.grid.rows[r][c];
      let col = &mut ctx.columns[c];
      if cell.len() <= col.natural {
        continue;
      }
      let cell_width = util::display_width(cell);
      col.natural = col.natural.max(cell_width);
    }
  }
}

// format one cell, or None if no changes are required
fn format_cell(ctx: &mut Context<'_>, r: usize, c: usize) -> Option<String> {
  let cell = &ctx.grid.rows[r][c];
  if cell.is_empty() {
    return None;
  }
  match ctx.columns[c].ty {
    ColumnType::Float | ColumnType::Int => {
      let value = *cell.value()?;
      let digits = match (value, ctx.options.sigs) {
        (Value::Float(x), Some(sigs)) => sig_digits(x, sigs),
        _ => ctx.options.digits,
      };
      Some(value.format(digits))
    }
    ColumnType::Percent => None,
    ColumnType::String => {
      // Ordinary strings return None; links save the URL before the cell becomes its label.
      let (anchor, href) = util::markdown_link(cell)?;
      ctx.links.insert((r, c), href.to_owned());
      Some(util::squish(anchor).into_owned())
    }
  }
}

// Decimals that keep `sigs` significant figures, without rounding away whole
// digits: 0.0456789 -> 0.0457, but 123456.7 -> 123,457 (sigs = 3).
fn sig_digits(value: f64, sigs: usize) -> usize {
  // power of ten of the leading digit after rounding, e.g. 12.3 -> 1, 0.0456 -> -2,
  // 9.996 -> 1 (rounds to 10.0)
  let rounded = format!("{value:.*e}", sigs - 1);
  let exponent: isize = rounded.split_once('e').and_then(|(_, e)| e.parse().ok()).unwrap_or(0);
  // cap decimals so tiny values like 1e-300 don't make huge cells
  (sigs as isize - 1 - exponent).clamp(0, 12) as usize
}

#[cfg(test)]
mod tests {
  use std::rc::Rc;

  use super::*;
  use crate::{
    Cell, Context, Grid, Resolved, Value,
    middleware::columns,
    num_locale::NumLocale,
    render::{context::Links, test_grid, test_options},
  };

  fn formatted(grid: Grid, f: impl FnOnce(&mut Resolved)) -> (Vec<Vec<Cell>>, Links) {
    let mut options = test_options();
    f(&mut options);
    let mut out = Vec::new();
    let mut ctx = Context::new(grid, options, &mut out);
    columns::run(&mut ctx);
    run(&mut ctx);
    (ctx.grid.rows, ctx.links)
  }

  #[test]
  fn test_format_numbers_and_empty_cells() {
    let (rows, _) = formatted(test_grid(["a", "b"], [["1234", ""]]), |_| {});
    assert_eq!(NumLocale::current().format_int(1234), rows[0][0]);
    assert_eq!(Some(&Value::Int(1234)), rows[0][0].value());
    assert_eq!("", rows[0][1]);
  }

  #[test]
  fn test_format_uses_digits_option() {
    let (rows, _) = formatted(test_grid(["a"], [["1234.567"]]), |options| options.digits = 2);
    assert_eq!(NumLocale::current().format_float(1234.567, 2), rows[0][0]);
  }

  #[test]
  fn test_format_uses_sigs_option() {
    let (rows, _) = formatted(test_grid(["a", "b"], [["0.0456789", "12"]]), |options| options.sigs = Some(3));
    assert_eq!(NumLocale::current().format_float(0.0456789, 4), rows[0][0]);
    assert_eq!(NumLocale::current().format_int(12), rows[0][1]);
  }

  #[test]
  fn test_sig_digits() {
    for (value, digits) in [
      (0.000123456, 6),
      (0.0456789, 4),
      (12.3456, 1),
      (123.456, 0),
      (123456.7, 0),
      (-0.0456789, 4),
      (1.0, 2),
      (0.0, 2),
      (9.996, 1),
      (-9.996, 1),
      (0.09996, 3),
      (1e-300, 12),
    ] {
      assert_eq!(digits, sig_digits(value, 3), "{value}");
    }
  }

  #[test]
  fn test_format_preserves_style() {
    let cell = Cell::parse_styled("1234".to_owned(), Some(Rc::new("\x1b[31m".to_owned())));
    let grid = Grid::from_cells(vec!["a".to_owned()], vec![vec![cell]]).unwrap();
    let (rows, _) = formatted(grid, |_| {});
    assert_eq!(Some("\x1b[31m"), rows[0][0].style());
  }

  #[test]
  fn test_format_extracts_markdown_links() {
    let (rows, links) = formatted(test_grid(["site"], [["[  search \t](https://google.com)"]]), |_| {});
    assert_eq!("search", rows[0][0]);
    assert_eq!(Some("https://google.com"), links.get(&(0, 0)).map(String::as_str));
  }

  #[test]
  fn test_malformed_markdown_link_stays_raw() {
    let (rows, links) = formatted(test_grid(["site"], [["[search](world)"]]), |_| {});
    assert_eq!("[search](world)", rows[0][0]);
    assert!(!links.contains_key(&(0, 0)));
  }

  #[test]
  fn test_vanilla_still_extracts_markdown_links() {
    let (rows, links) = formatted(test_grid(["site"], [["[search](https://google.com)"]]), |options| {
      options.vanilla = true;
    });
    assert_eq!("search", rows[0][0]);
    assert_eq!(Some("https://google.com"), links.get(&(0, 0)).map(String::as_str));
  }
}
