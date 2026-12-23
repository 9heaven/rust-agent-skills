# Dioxus 0.7

Source: R4, plus the Dioxus author's own guide (jkelleyrtp/rust-claude-skills, reference only). Checked against dioxus 0.7.10. 0.8 is alpha and renames crates and events: do not mix its docs with 0.7 code.

**Choose it for** UI in Rust across web, desktop and phone, or a site and API in one crate. **Know this:** desktop and mobile still draw in the system WebView. Rust UI does not mean native widgets. The WGPU renderer is experimental.

## Start

```bash
cargo binstall dioxus-cli     # or: cargo install dioxus-cli (slow)
dx new my-app && cd my-app
dx doctor
dx serve --platform desktop   # or web, android, ios
dx bundle --release --platform desktop
```

`templates/dioxus/` compiles for desktop with plain `cargo build`, without `dx`. Confirm flags with `dx serve --help`; they changed between releases.

## State rules

- `use_signal` for source data, `use_memo` for anything computed from it. Never copy derived data into a second signal.
- `use_resource` for async loading, `use_action` or an event handler for user-triggered work, `use_effect` last.
- Hooks run at the top of the component, every time: never in an `if`, loop or closure.
- Never write a signal while rendering. It loops.
- Do not hold `.read()` or `.write()` across `.await`, or while calling something that touches the same signal. It panics at run time.
- List `key` is a stable id, never the index.
- Props need `Clone + PartialEq`. Pass a `Signal`, not `Rc<RefCell<_>>`.
- Large nested state: `#[derive(Store)]`, so one field changing does not redraw everything.

`cx`, `Scope`, `use_state` and `use_ref` mean the example is from 0.4 or older. Discard it.

## Platforms

Give each platform a Cargo feature (`web`, `desktop`, `mobile`) and gate its dependencies. Web needs `rustup target add wasm32-unknown-unknown`. Android variables are in `references/release.md`. iOS needs a Mac.

## Fullstack

- `#[get("/path")]` / `#[post("/path")]` functions run on the server. They are public endpoints: check auth inside each one.
- Server-only crates (database, secrets) go behind the `server` feature so they never reach the WASM bundle.
- Server and client must render the same first frame. For random values, time or fetched data use `use_server_future` or `use_server_cached`.

## Gates

Build each promised platform by name, `dx check`, run the bundled app, reload a nested route on web, look at bundle size.

Docs: https://dioxuslabs.com/learn/0.7/
