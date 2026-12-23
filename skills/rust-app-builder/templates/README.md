# Templates

Our own minimal starters. Copy to a new folder first, never build in here. Each is standalone.

| Folder | Try it |
|---|---|
| `core` | `cargo test` |
| `tui`, `web`, `game` | `cargo test`, then `cargo run` (`game`: add `--features client` for a window) |
| `slint`, `dioxus`, `gpui` | `cargo run` |
| `tauri` | overlay, see below |

`tauri` replaces files inside a fresh `create-tauri-app --template vanilla-ts` project:
1. Copy the three files over the scaffold's.
2. In `src-tauri/Cargo.toml` replace `tauri-plugin-opener = "2"` with `thiserror = "2"`. Remove `@tauri-apps/plugin-opener` from `package.json`.
3. In `tauri.conf.json` set `app.withGlobalTauri` to `false` and `app.security.csp` to:
   `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost`

`Cargo.toml` files end with an empty `[workspace]` so they build alone. Remove that line when joining a workspace.
Lock files are left out on purpose: the first build resolves current versions, so rerun the tests after copying.
