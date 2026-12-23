# Terminal apps and command-line tools

Sources: S5 (Ratatui), S3 `rust-cli`. Checked with ratatui 0.30.2.

## Full-screen terminal app

`templates/tui/`: message, update, view, with tests for key handling and drawing.

- **Windows sends key press and key release.** Accept only `KeyEventKind::Press`, or every key acts twice. S5's examples miss this check.
- `ratatui::run(...)` restores the terminal on exit and on panic. Call `color_eyre::install()` before it. Do not write your own panic hook.
- Use `ratatui::crossterm`, not a separate `crossterm` dependency. Two versions means events that never match.
- `view` only draws. No I/O, no state changes.
- Drawing is testable: `TestBackend`, then read the buffer.
- Network or background work: tokio, `EventStream`, `select!`, bounded channels, a tick only while something animates.
- Avoid hard-coded black and white text. Terminals have both themes.
- 0.30 renames: `Alignment` is `HorizontalAlignment`, `block::Title` is gone. Older snippets will not compile.
- Turning off default features also turns off `layout-cache`. Put it back.

## Command-line tool

- Data to stdout, everything else to stderr. `--json` output is a contract.
- Exit 0 success, 1 failure, 2 bad usage. Return `ExitCode` from `main`; `process::exit` skips cleanup.
- `println!` panics when piped into `head`. Use `writeln!` and treat a broken pipe as success.
- Paths are `PathBuf`, never forced through UTF-8.
- Settings order: default, user file, project file, environment, flag.
- Never prompt when stdin is not a terminal. Destructive commands need an explicit flag.
- Write a temp file beside the target, then rename.
- No passwords as arguments. They show in process lists.
- Test the built binary through `env!("CARGO_BIN_EXE_<name>")`.
