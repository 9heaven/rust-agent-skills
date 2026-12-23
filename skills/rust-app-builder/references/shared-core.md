# Shared Rust core with native phone UI (UniFFI)

Source: S3. Checked with uniffi 0.33.0: `templates/core/` passes its tests and generates Kotlin and Swift on Windows. The `cargo ndk` command below also built arm64 and x86_64 libraries with 16 KB alignment. The bindings were not compiled in Android Studio or Xcode.

**Choose it when** the app must feel fully native on iPhone and Android and has real logic worth sharing. **Cost:** two UIs. If the UI is ordinary forms and lists, Tauri is cheaper.

## Shape

```text
core crate      plain Rust logic, no FFI types (split out once it grows)
ffi crate       thin UniFFI adapter        -> templates/core
android/        Compose UI + one wrapper module around the generated Kotlin
ios/            SwiftUI + one wrapper package around the generated Swift
```

## Boundary rules

- Proc macros only: one `uniffi::setup_scaffolding!()` in `lib.rs`. No `.udl` file. (R5's example uses UniFFI 0.27 with UDL. That is the old way.)
- State and behaviour are an `Object` (a handle, `Send + Sync`). Data is a `Record` (copied on every call).
- No `usize`, no borrowed returns. Use `u64`, owned values or `Arc`.
- Every call that can fail returns `Result<_, E>` where `E` derives `uniffi::Error`, flat, with stable variants.
- A call that does not return `Result` must never panic. In Swift that kills the app.
- Keep `panic = "unwind"` in the shipping profile. Tauri's scaffold uses `abort`: do not copy that profile here.
- Kotlin objects free memory on `close()` or `use { }`, not when you expect.
- Run calls off the main thread. Cancel with an atomic flag checked inside loops. Map `Cancelled` to Kotlin `CancellationException` and Swift `CancellationError`.
- Progress: one coarse callback, rate-limited in Rust.
- UI code never sees generated types. Only the wrapper does.

## Generate bindings

```bash
cargo rustc --release --crate-type cdylib --lib
cargo run --features cli --bin uniffi-bindgen -- generate target/release/app_core.dll \
  --language kotlin --language swift --no-format --out-dir bindings
```

(`.so` on Linux, `.dylib` on Mac.) The generator is built from this crate, never `cargo install`ed, so it always matches the runtime. Commit bindings with the Rust change and make CI fail when regenerating produces a diff. A changed record field is **not** caught by UniFFI's checksum: always ship bindings and library together.

## Android library

Targets map to folders by Android's own names: `aarch64-linux-android` to `jniLibs/arm64-v8a`, `armv7-linux-androideabi` to `armeabi-v7a`, `x86_64-linux-android` to `x86_64`. A wrong folder name is ignored silently.

```bash
cargo ndk -t arm64-v8a -t x86_64 -o <app>/src/main/jniLibs rustc --profile ship --crate-type cdylib --lib
```

The Kotlin side needs `net.java.dev.jna:jna:<5.12+>@aar`. Link flags and the 16 KB page rule are in `references/release.md`.

## iOS library (Mac only)

1. Build `staticlib` for `aarch64-apple-ios` and `aarch64-apple-ios-sim` with one `IPHONEOS_DEPLOYMENT_TARGET`.
2. Put the header and `module.modulemap` in `headers/<Module>/` for each slice.
3. `xcodebuild -create-xcframework` with both. Never `lipo` a device and a simulator library together.
4. One Rust staticlib per app. Two clash.

Hand-written JNI or C ABI only when UniFFI cannot do it. Then read S3's `rust-jni` or `rust-swift-ffi` at the pinned commit (`references/upstream.md`).
