[![test](https://github.com/gurgeous/tennis/actions/workflows/ci.yml/badge.svg)](https://github.com/gurgeous/tennis/actions/workflows/ci.yml)

<img src="./assets/logo.png" width="60%">

# Tennis

`tennis` is a small CLI for printing stylish CSV tables in your terminal. Rows will be truncated to fit, and it will automatically pick nice colors to match your terminal. Written in Rust. Demo:

<img src="./assets/screenshot.png" width="80%">

### Installation

#### Brew/macOS

```sh
$ brew install tennis
```

#### mise

```sh
$ mise use -g github:gurgeous/tennis
```

#### Linux tarball

Download a binary from https://github.com/gurgeous/tennis/releases. Copy it somewhere in your `PATH`. I like to use `~/.local/bin`. Also see the optional bash/zsh completions and man page in `extra/`.

#### Build from source

```sh
# this will build target/debug/tennis
$ mise trust && mise install
$ cargo build                  # or use `just build`
```

### Important Features

- auto-layout to fit your terminal window
- auto-themes to pick light or dark based on your terminal background
- auto-format numbers
- auto-detect CSV vs TSV (or semis, or pipes)
- also works great with JSON/JSONL or SQLite
- titles, row numbers, zebra stripes, border styles, color scales
- sorting, filtering, head/tail
- `--peek` to get a quick summary

### Options

```
Usage: tennis [OPTIONS] [FILE]

Popular options:
  -n, --row-numbers      Turn on row numbers
  -t, --title <string>   Add a title to the table
      --border <border>  Table border style (rounded|thin|double|...)
  -p, --pager            Send output through $PAGER or less
      --peek             Show csv shape, sample, and handy stats
  -z, --zebra            Turn on zebra stripes

Sort, filter, etc:
      --deselect <headers>  De-select comma-separated headers
      --select <headers>    Select or reorder comma-separated headers
      --sort <headers>      Sort rows by comma-separated headers
  -r, --reverse             Reverse rows (helpful for sorting)
      --shuffle             Shuffle rows into random order
      --head <int>          Show first N rows
      --tail <int>          Show last N rows
      --filter <string>     Only show rows that contain this text

Table layout:
  -b <headers>         Make these columns Bigger
  -bb <headers>        Make even BIGGER (p90)
  -bbb <headers>       Make BIGGEST (full width)
      --width <width>  Set table width, or try (min|max)

Other options:
      --color <color>     Turn color off and on (on|off|auto)
  -d, --delimiter <char>  Set CSV delim (can be any char or "tab")
      --digits <int>      Digits after decimal for float columns
      --sigs <int>        Significant figures for float columns
      --scale <headers>   Add red-to-green color scale
      --rscale <headers>  Like --scale, but green-to-red
      --skip <int>        Skip first N lines, e.g. metadata above the header
      --table <table>     Select the db table (for sqlite)
      --theme <theme>     Select color theme (auto|dark|light)
      --vanilla           Disable numeric formatting
  -h, --help              Get help
  -v, --version           Show version number and exit
```

Note that color defaults to `on`. Tennis likes to be colorful.

### File Formats

Tennis supports CSV-like, JSON, and SQLite. It will infer the format using both the filename (if present) and the first few bytes of input. When reading a CSV it tries to sniff the correct delimiter from the first few rows. JSON can be a full array of objects, JSONL/NDJSON, or even just a single JSON object, in which case the pairs become rows. Sqlite files are read through the external `sqlite3` CLI. Use `--table` to pick a specific table; otherwise tennis chooses one automatically.

Tennis works fine with Unicode and emoji content. Calculating non-ASCII display width can be complicated, so tennis includes simple heuristics for common cases.

### Colors, Themes, Appearance

Tennis picks a color theme based on the color of your terminal. Color is on by default. It also honors `NO_COLOR=1`. Use `--border`, `--row-numbers`, `--title`, and `--zebra` for more bling. Tennis supports the same borders as `nushell`.

<img src="./assets/bling.png" width="60%">

### Big, Bigger, Biggest

Terminal width is pulled from your terminal, or defaults to 80 if we can't figure it out. Use `--width` to override the table width, like `--width 1000` or even `--width max`.

Use `-b` (big), `-bb` (bigger) and `-bbb` (biggest) to enlarge a specific column. With `-b`, the table will still fit into the terminal width, while `-bb` & `-bbb` usually cause the table to overflow.

It's common to use `--pager` / `-p` to turn on a pager. This is perfect for tables with many rows, or tables that overflow terminal width due to `--width` or `-bb` or `-bbb`.

Note how tennis works really hard to fit tables into the given width. See [layout.rs](./src/middleware/layout.rs) if you want the hairy details on autolayout.

<img src="./assets/resize.gif" width="80%">

### Data, Selection, Order

Tennis has a few ways to organize your data. Pick the display columns with `--select` or `--deselect`. Sort rows with `--sort` and an optional `--reverse`. Or maybe you want to `--shuffle` into a random order. Use `--head` and `--tail` to only show a few rows, or `--filter` to grep for data.

Numeric columns are detected and formatted/aligned. You can turn that off with `--vanilla`.

### Peek

Sometimes you just want to get a quick look at a data file. Use `--peek` to get a sense of data shape, fill rate, and formats:

<img src="./assets/peek.png" width="40%">

### Similar Tools

We love CSV tools and use them all the time! Here are a few that we rely on:

- [bat](https://github.com/sharkdp/bat) - syntax highlights CSV files, and many others
- [csvlens](https://github.com/YS-L/csvlens), [tabiew](https://github.com/shshemi/tabiew) & [tidy viewer](https://github.com/alexhallam/tv) - great viewers for CSV files, beautiful and fun
- [miller](https://github.com/johnkerl/miller) - CSV processing and transformation
- [nushell](https://www.nushell.sh) - modern shell with first-class structured table data
- [qsv](https://github.com/dathere/qsv) - filter, sort, combine, join... (a fork of [xsv](https://github.com/BurntSushi/xsv))
- [table_tennis](https://github.com/gurgeous/table_tennis) - my own project, the basis for this one
- [Terminal::Table](https://github.com/tj/terminal-table) - wonderful Ruby gem for pretty-printing tables, great for non-hash data like confusion matrices
- [visidata](https://www.visidata.org) - the best for poking around large files, it does everything

### Changelog

#### 0.8.2 (unreleased)

- add --sigs for significant figures #94 (@markart25)
- fix valid sqlite-prefixed table names being hidden

#### 0.8.1 (Nov '26)

- moved to homebrew-core, thanks @chenrui333 and @chrisfinazzo #79
- add --skip for skipping lines above the header #78 (@igorshubovych)
- freeze table headers with less #80 (@gigaimage)
- ansi faint borders (instead of gray) #76 (@forthrin)
- fix rare tty leak when piping to less #76 (@forthrin)
- dodge escaping issues with sqlite blobs #76 & #86 (@forthrin)
- --peek numerics table with percentiles & outliers #88 (@forthrin)
- put a cap on length of ints, so chat.db displays nicely
- fix missing minus between -1 and 0 #91 (@kawarimidoll)
- fix missing headers with sqlite 3.52-53 / macOS 27 #90 (@kawarimidoll)

#### 0.8.0 (Sep '26)

- improve zebra, blend with terminal bg #64 (@RVC2020)
- store typed cells, honor locale #66 (@RVC2020)
- support col args by index #66 (@RVC2020)
- crude support for ansi in cells #72 (@RVC2020)
- static linux builds with musl and mimalloc #74 (@jlorince)
- merged unreleased crate back into app

#### 0.7.1 (Jul '26)

- build for older ubuntu 22 (#62)

#### 0.7.0 (Jul '26)

- zig => rust
- new and greatly improved autolayout
- support for `-b -bb -bbb` to Biggify columns
- `--pager / -p` fixed
- fix NO_COLOR=1
- support wide east asian chars #55 (@tijptjik)
- keep common code columns like zip, phone, sku, and isbn as strings
- added --scale and --rscale for color scales, like Google Sheets

#### 0.6.0 (Jun '26)

- improve layout for near-fit and bloated columns
- some windows fixes, hopefully #47

#### 0.5.0 (Apr '26)

- centralize env handling. #45
- switch to ANSI 256 for some older terminals #43 (@dwormuth)
- style numeric columns. #35 (@jakob1379)
- `--width min` to layout based on header width, or `--width max` to disable truncation
- percent columns are justified (thanks @nkriege)
- experimental windows binaries #38 (@S-U-V-E-N-D-U-P-A-N-D-A)
- experimental macos-intel binaries #40 (@nafarinha)

#### 0.4.0 (Apr '26)

- `--border` styles based on `nushell` / `tabled` crate.
- auto-detect CSV delimiters
- JSON! Works with a JSON array, JSONL, or even just a single object
- SQLite! Relies on `sqlite3` CLI
- `--filter`, `--sort`, `--reverse`, `--shuffle`, `--zebra`, `--head` and `--tail`
- `--select` and `--deselect` for choosing columns
- `--pager` to send output through your pager (usually less)
- `--peek` for shape, a few sample rows, and compact column stats
- `doomicode`, best-effort Unicode width for emojis, etc

#### 0.3.0 (Mar '26)

- Custom `--delimiter` for tsv, semicolon, etc. #5 (@markhm)
- Auto numeric formatting, including delims and rounding for int/float columns. Disable with --vanilla.
- man page & shell completions

#### 0.2.0 (Mar '26)

- Initial release.

### Special Thanks

- I copied the header color themes from [tabiew](https://github.com/shshemi/tabiew). Great project!
- Border styles from [nushell](https://www.nushell.sh) and [tabled](https://github.com/zhiburt/tabled) crate. Thanks guys!
