# Desktop UI without a WebView: Slint and GPUI Kit

Sources: S1, S2. Checked with slint 1.19.1 (built, window opened) and gpui-kit 1.1.0 (`cargo check` and clippy only, not launched).

| | Slint | GPUI Kit |
|---|---|---|
| UI written in | `.slint` markup | Rust builder calls |
| Best at | small, tidy apps; embedded screens | dense tools, huge lists, editors, charts |
| Platforms | Windows, Mac, Linux, embedded; Android and iOS supported but younger | Windows, Mac, Linux |
| Licence | **Three-way, read below** | Apache-2.0 |
| Risk | licence terms | API moves fast; examples go stale |

## Slint

**Licence first.** Pick one: GPLv3 (your app is open source), royalty-free (closed desktop, mobile, web apps, and you must show Slint attribution, e.g. the `AboutSlint` widget), or paid (needed for closed embedded). Tell the user which one applies before building.

`templates/slint/`: `build.rs` compiles `ui/main.slint`, `slint::include_modules!()` brings it in.

- Two globals: one for data Rust pushes in, one for actions the UI calls. Do not thread callbacks through every component.
- Keep an `Rc<VecModel<T>>` and mutate it. Replacing the model resets the list.
- UI objects live on the main thread. From another thread use `slint::invoke_from_event_loop` with a `Weak` handle.
- Interpolation is `"\{value}"`. There is no `em`, no `hsl()`. Lengths need units: `n * 1px`.
- `padding` and `spacing` work only on layouts.
- Names change: `row-clicked` in markup is `on_row_clicked` in Rust.
- Preview with `slint-viewer ui/main.slint` or the VS Code extension. Slint's MCP preview server is optional; nothing here needs it.

## GPUI Kit

`templates/gpui/`. Depend on `gpui-kit` alone and `use gpui_kit::*;`. Plain `gpui` is a different, lower-level crate.

- `gpui_kit::init(cx)` first, then `gpui_kit::open_window`, which mounts the root that dialogs and notifications need.
- Simple parts (Button, Checkbox) are built in `render`. Parts with state (Input, Select, Table) hold an `Entity<State>` in your view, created once in `new`.
- After changing view state call `cx.notify()`. Nothing redraws otherwise.
- Store subscriptions on the view. A dropped one stops firing.
- Element ids come from your data, not the list position.
- Colours from `cx.theme()`, never hex.
- Slow work: `cx.background_spawn`, then update the entity. Keep the `Task`, or detach it on purpose.
- **Never guess a method name.** Fetch `https://gpui-kit.com/component/<name>.md` or `https://gpui-kit.com/llms.txt` first.

## Design

Both: keyboard first, resizable panes, visible focus, Escape closes the top layer, buttons that name the action (`Delete invoice`, not `OK`). Then run `references/desktop-feel.md`.
