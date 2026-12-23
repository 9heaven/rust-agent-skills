# Web backends (and Rust in the browser)

Sources: S3 `rust-networking` and `rust-wasm`; the Axum template is original. Checked with axum 0.8.9. None of the ten upstream skills is a full web-backend guide, so read the Axum docs for anything beyond this.

## Axum

`templates/web/`: router in a function, so tests call it without opening a port.

- Path syntax is `/items/{id}`. `:id` is 0.7 and panics at start-up.
- Handlers return `Result<_, AppError>`; one `IntoResponse` maps errors. Log detail, send the client a safe message.
- `State` holds cheap clones (pool, client). One pool per process.
- Body extractors (`Json`) go last in the argument list.
- Parameterised SQL only. Check auth in every handler or a layer, and test the denied case.
- Set limits yourself: body size, request timeout, concurrency. `axum::serve` has no header-read timeout, so keep it behind a proxy when public.
- Graceful shutdown waits forever for open connections. Add a deadline.
- `reqwest` has no default timeout. Set total and connect. Retry only safe requests, with backoff.
- Bind `127.0.0.1` in development.

## Browser (WASM)

UI: Dioxus web, or Leptos for web-only sites (0.8 stable; not covered by the sources here). For one heavy function in a normal site, compile only that.

- `wasm32-unknown-unknown` has no files, threads or `Instant::now()`.
- The `wasm-bindgen` CLI must match the locked crate version exactly.
- Ship a release build and check its size. A marketing page should not be WASM: it costs load time and SEO for nothing.

Hosting: shared cPanel hosting will not usually run a Rust server. Plan a VPS or container host, and ask before buying one.
