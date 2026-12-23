# Platform set-up, packaging and release

Sources: R1 (release gates), S3 (Android, iOS), official Tauri and Android docs read 23-Dec-2026. Store rules, certificates and SDK minimums change: re-read the official page before every release.

## What can be built where

| Target | Build on | Needs |
|---|---|---|
| Windows | Windows | MSVC Build Tools, WebView2 for Tauri and Dioxus |
| Android | Windows, Mac, Linux | JDK, SDK, NDK, Rust Android targets |
| Mac, iOS | **Mac only** (own, rented, or CI runner) | Xcode; Apple Developer account to distribute |
| Linux | Linux (or CI, WSL) | WebKitGTK packages for Tauri and Dioxus |

## Android variables

Java ships inside Android Studio. If `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME` are not set, set them for the session. Windows, in Git Bash:

```bash
export JAVA_HOME="C:/Program Files/Android/Android Studio/jbr"
export ANDROID_HOME="$LOCALAPPDATA/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/<version>"      # ls "$ANDROID_HOME/ndk"
```

The usual SDK folder is `~/Library/Android/sdk` on Mac and `~/Android/Sdk` on Linux.

## Test results

Run on 23-Dec-2026 on one Windows 11 PC with Rust 1.100.1 (first builds, partly in parallel, so times are rough):

| Check | Result |
|---|---|
| `core`, `tui`, `web`, `game` tests, Tauri command tests | passed |
| Clippy with warnings denied, all eight templates | passed |
| Tauri Windows installer (NSIS, unsigned) | built, 1.32 MiB, about 7 min; app window opened. Installer itself not run |
| Slint and Dioxus desktop (debug) | built, window opened |
| GPUI, Bevy with `client` | `cargo check` only, never launched |
| Tauri Android debug APK, arm64, NDK 30 | built, about 5 min; ZIP and ELF 16 KB checks passed. Not installed on a device |
| Release AAB, Play signing | not run |
| Mac, iOS, Linux, Dioxus web and mobile | not run |

Windows denies the symlink Tauri wants for the Android library and it falls back to a copy. That warning is harmless.

## Windows

- `npm run tauri build -- --bundles nsis` makes a setup `.exe`. MSI also needs the VBSCRIPT Windows feature.
- Unsigned installers trigger SmartScreen warnings. Signing needs a paid certificate or signing service: ask first. A valid signature still takes time to earn reputation.
- Test: install, launch, upgrade over the old version, uninstall, on an account that is not a developer's.

## Android

```bash
npm run tauri android init                                         # once
npm run tauri android dev                                          # device or emulator
npm run tauri android build -- --debug --apk --target aarch64      # test APK
npm run tauri android build -- --aab                               # Play upload
```

- Play blocks updates without 16 KB page support from **1 February 2027** (apps targeting API 35+). NDK 28+ aligns 64-bit libraries by default. Prove it on the final file, prebuilt libraries included:
  - `llvm-readelf -lW lib.so`: every 64-bit LOAD segment shows `0x4000` or more
  - `zipalign -c -P 16 -v 4 app.apk` (build-tools 35+)
- `RUSTFLAGS` in the environment silently replaces the project's Android link flags. Unset it.
- The upload keystore is permanent. Creating it, storing it and backing it up is the user's decision. Never commit it.
- The first Play upload is made by hand in the Console. New personal accounts may face a closed-testing requirement: check the Console early, it can add weeks.

## Mac and iOS (on a Mac)

- `rustup target add aarch64-apple-ios aarch64-apple-ios-sim`, then `npm run tauri ios init`, `ios dev`, `ios build`.
- Direct Mac downloads: Developer ID signing, notarise, staple, then test on a Mac that never saw the project. The Mac App Store also requires the sandbox.
- Simulator passing does not prove the device. Test one real phone.
- No Mac to hand: a GitHub Actions macOS runner can build. It can cost money on private repos, so ask.

## Linux

AppImage for wide reach, `.deb` or `.rpm` for package managers. Build on the oldest distribution you support. Test Wayland and X11.

## Updates

- One updater per channel. Store builds must not self-update.
- Tauri updater: `bundle.createUpdaterArtifacts: true`, HTTPS `endpoints`, `pubkey`. Keep the private key backed up: lose it and installed apps can never update.
- To roll back, ship a new higher version. Migrations must survive that.

## Release gate

- [ ] Same version in Cargo, app config, installer, store
- [ ] Built from a clean checkout with `--locked`
- [ ] Tests and lints pass; `rust-code-quality` gate done
- [ ] The exact file being shipped was installed and launched
- [ ] Offline, denied permission, upgrade and uninstall tried
- [ ] No dev URLs, test keys or debug features inside
- [ ] Privacy text matches what the app collects
- [ ] Untested platforms listed by name
- [ ] The user said yes to signing and publishing

Official pages: https://v2.tauri.app/distribute/ , https://developer.android.com/guide/practices/page-sizes , https://developer.apple.com/app-store/review/guidelines/
