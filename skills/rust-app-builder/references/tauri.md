# Tauri 2

Sources: R1 (architecture, security, release), R3 (snippets, corrected below), R5 (feel). Checked against tauri 2.13.1. Tauri 3 is alpha: do not start on it.

**Choose it for** one codebase across five platforms with a web UI. **Avoid it for** heavy 3D, or when every animation must match the OS.

## Start

```bash
npx -y create-tauri-app@latest my-app --template vanilla-ts --manager npm --identifier <reverse.dns.id> --yes
cd my-app && npm install && npm run tauri dev
```

Other templates: `react-ts`, `vue-ts`, `svelte-ts`. Then apply `templates/tauri/` (typed command, stable errors, progress channel, tests). The identifier is permanent once published: ask the user.

`src-tauri/src/main.rs` only calls `lib.rs::run()`. All setup lives in `lib.rs`, because mobile has no `main`. Keep `crate-type = ["staticlib", "cdylib", "rlib"]`.

## Boundary

| Need | Use |
|---|---|
| One request, one answer | command |
| Ordered progress or a stream | `tauri::ipc::Channel` |
| Small broadcast (theme changed) | event |
| Shared pool or service | `.manage(state)` + `State<'_, T>` |

- Command: deserialize, validate, call plain Rust, map the error. No business logic in it.
- Errors cross as `{ code, message }`. Never send `anyhow` chains, paths or SQL to the UI.
- JS sends camelCase top-level arguments. Nested structs need `#[serde(rename_all = "camelCase")]` themselves.
- Async commands take owned types, or return `Result` when they borrow `State`.
- Do not hold a `std` lock across `.await`. Tauri already shares managed state; no extra `Arc` needed.
- Wrap every `invoke` in one typed frontend module. Components never see command names.
- Listener set-up is async: if the component unmounts first, call the unlisten function when it resolves.

## Permissions

Plugin and core calls from the UI are denied unless a file in `src-tauri/capabilities/` grants them to that window label. Your own commands are different: they are callable by any local window unless you restrict them in `build.rs` with `AppManifest::commands`, so validate inside the command.

- Start from `core:default` and add single permissions. Scope file paths and URLs.
- Read real names from `src-tauri/gen/schemas/desktop-schema.json` after adding a plugin. Do not guess.
- Split desktop-only and mobile-only capabilities with `"platforms"`.
- Set a CSP. The scaffold ships `"csp": null`, which is no protection. The template has a tight one.
- Never enable remote content with command access without the user's yes.

### Wrong names that circulate (R3 has these)

| Seen in examples | Tauri 2 reality |
|---|---|
| `fs:allow-create-dir`, `fs:allow-remove-file` | `fs:allow-mkdir`, `fs:allow-remove` |
| `clipboard-manager:allow-read` / `allow-write` | `allow-read-text` / `allow-write-text` |
| `notification:allow-send` | `notification:allow-notify` |
| `shell:allow-open` | deprecated since 2.1; use the `opener` plugin |
| updater `"active"`, `"dialog"` | v1 keys. v2 has `endpoints`, `pubkey`, and you build the prompt |
| `bundle.identifier` | top-level `identifier` |
| `@tauri-apps/api/tauri` | `@tauri-apps/api/core` |

## Data

| Data | Where |
|---|---|
| Small settings | `store` plugin, one owner (Rust or UI, not both) |
| Records | SQLite behind Rust functions; released migrations are never edited |
| Tokens | OS credential store, from Rust |
| User's documents | dialog picker, then that path only |

Save valuable files by writing a temporary sibling, then renaming. On Android a picked file is a content URI, not a path.

## Frontend

Tauri ships static files. There is no Node server in the app. Next.js needs `output: 'export'`, SvelteKit the static adapter, Nuxt `ssr: false`. Fix the dev port (`strictPort: true`) and make Vite ignore `src-tauri`.

## Desktop extras

Register `single-instance` first, before other plugins. Tray clicks are unreliable on Linux, so every tray action also needs a menu item. Autostart is opt-in only. Decide what closing the last window does. Sidecars: only when no Rust crate does the job; one binary per target triple, fixed arguments, killed on exit.

## Triage

| Symptom | Check |
|---|---|
| White window | `devUrl` port, `frontendDist` path, console, then CSP |
| `Command x not found` | missing from `generate_handler!` |
| `not allowed` | capability missing, or wrong window label |
| Works in dev, fails installed | CSP, asset paths, SSR features, resources not bundled |
| Works on desktop, fails on phone | plugin has no mobile support; see its platform table |
| Phone cannot load dev server | bind to `TAURI_DEV_HOST`, trusted Wi-Fi only |

## Gates

`cargo test` and clippy in `src-tauri`, `npm run build`, `npm run tauri build`, install it, launch it with no dev server running. Then `references/release.md`.

Docs: https://v2.tauri.app/llms.txt
