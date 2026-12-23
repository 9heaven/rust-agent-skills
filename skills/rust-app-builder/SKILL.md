---
name: rust-app-builder
description: "Use when choosing a stack for, building, packaging or debugging an app in Rust: desktop, mobile, web, terminal or game. Covers Tauri 2, Dioxus, Slint, GPUI Kit, UniFFI, Ratatui, Axum and Bevy, with compile-tested starter templates."
license: MIT
metadata:
  version: "1.0.0"
  tags: "rust, tauri, dioxus, slint, gpui, uniffi, ratatui, axum, bevy, android, ios, windows, macos"
---

# Rust App Builder

Pick a stack, start from code that compiles, prove it on each target, then ship. Load `rust-code-quality` as well whenever you write or review `.rs` files.

## When to Use

Starting, extending, packaging or debugging an app in Rust, or deciding whether to use Rust at all. Not for a plain Rust question or a code review: `rust-code-quality` covers those alone.

## 1. Pick the stack

Existing project: keep its stack and pinned versions. New project: take the first row that fits.

| Need | Stack | Read | Start from |
|---|---|---|---|
| One codebase for Windows, Mac, Linux, Android, iOS, web-style UI | **Tauri 2** (default) | `references/tauri.md` | `templates/tauri/` over the official scaffold |
| Same reach, but UI written in Rust, or web + app from one crate | Dioxus 0.7 | `references/dioxus.md` | `templates/dioxus/` |
| Phone app with real SwiftUI / Compose UI, logic shared in Rust | UniFFI core | `references/shared-core.md` | `templates/core/` |
| Light desktop app, no WebView; also embedded | Slint | `references/native-gui.md` | `templates/slint/` |
| Dense, very fast desktop tool (editor, trading, log viewer) | GPUI Kit | `references/native-gui.md` | `templates/gpui/` |
| Launcher-grade Mac + Windows polish, long runway | Native shells + WebView + Rust core | `references/desktop-feel.md` | none |
| Terminal app or command-line tool | Ratatui / clap | `references/tui-cli.md` | `templates/tui/` |
| API or web backend | Axum | `references/web.md` | `templates/web/` |
| Game or 3D | Bevy 0.20 | `references/bevy.md` | `templates/game/` |

Say so plainly when Rust is the wrong tool: a content site, an online shop, or a one-OS app with no shared logic.

Ask only what changes the row: which platforms, who uses it, offline or not, store or direct download. Assume Tauri 2 otherwise and say you assumed it.

## 2. Build in this order

1. **Check the machine.** `rustc -V`, `rustup target list --installed`, plus the target's section in `references/release.md`. Read versions live; do not trust this file for them.
2. **Scaffold, compile untouched, then edit.** A broken scaffold is a machine problem, not a code problem.
3. **Put logic in a plain Rust module or crate** with no UI types. It is testable without a window and can move to another stack.
4. **One vertical slice:** type, tested logic, thin adapter, permission, UI call, error shown to the user. Compile before the next feature.
5. **Test on every promised target.** Compiling for Android proves nothing about iOS, and a dev server proves nothing about the packaged app.
6. **Package and launch the real artifact** before saying it works.

Report `passed`, `failed` and `not run` separately. Never fold `not run` into `passed`.

## 3. Rules that hold for every stack

- UI input, IPC, deep links, dropped files and imported data are untrusted. Validate in Rust.
- Secrets never go in frontend code, a settings file, logs or a command line. Use the OS credential store.
- Expose product actions (`save_invoice`), never generic power (`run_command`, `read_any_path`, `execute_sql`).
- Long work reports progress, can be cancelled, and never blocks the UI thread.
- Do not invent an API. Check docs.rs for the version in `Cargo.lock`. Most Rust GUI examples online are for older majors.
- Apple builds need a Mac with Xcode, or a cloud Mac. No skill or flag avoids that.

## 4. Ask the user first

Creating or using signing keys, spending money, store uploads, notarisation, publishing an updater feed, choosing the permanent bundle identifier. Local builds, debug installs and emulator runs need no permission.

## 5. What has been tested

See `references/release.md`, section "Test results", for what was built, what was only compile-checked and what was never run.

## 6. Keeping this current

These skills are distilled from ten upstream skills pinned by commit in `references/upstream.json`. When the user says "check my Rust skills for updates", follow `references/upstream.md`. The checker is read-only; it never edits a skill by itself.
