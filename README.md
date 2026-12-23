# Rust Agent Skills

Two skills that help an AI agent build Rust apps and write better Rust. They are Markdown in the open [Agent Skills](https://agentskills.io) format, with starter code and one Python script.

| Skill | Use it for | Version |
|---|---|---|
| [rust-app-builder](skills/rust-app-builder/SKILL.md) | Choosing a framework, then building, testing and packaging an app | 1.0.0 |
| [rust-code-quality](skills/rust-code-quality/SKILL.md) | Writing, reviewing and fixing Rust code | 1.0.0 |

## Which stack it picks

| You want | It uses | Template |
|---|---|---|
| One app for Windows, Mac, Linux, Android and iOS | Tauri 2 (the default) | `tauri` |
| The same reach with the UI in Rust | Dioxus 0.7 | `dioxus` |
| SwiftUI and Compose screens over shared Rust logic | UniFFI | `core` |
| A light desktop app with no WebView | Slint | `slint` |
| A dense, fast desktop tool | GPUI Kit | `gpui` |
| A terminal app | Ratatui | `tui` |
| An API or web backend | Axum | `web` |
| A game | Bevy 0.20 | `game` |

## Install

While this repo is private, your GitHub login needs access to it.

Claude Code:

```
/plugin marketplace add 9heaven/rust-agent-skills
/plugin install rust-agent-skills@rust-agent-skills
```

Any agent, with the `skills` CLI:

```bash
npx skills add 9heaven/rust-agent-skills
```

By hand: copy both folders inside `skills/` into your agent's skills directory. Keep them side by side.

## What to say

- "Build me a desktop and Android app that does X"
- "Which Rust framework should I use for X?"
- "Review this Rust code"
- "Check my Rust skills for updates"

## Tested, and not tested

Run on 23 December 2026 on one Windows 11 PC with Rust 1.100.1.

| Check | Result |
|---|---|
| Tests in the five templates that have them | Passed |
| Clippy with warnings denied, all eight templates | Passed |
| Tauri, Slint and Dioxus desktop apps | Built, window opened |
| Tauri Windows installer | Built, not run |
| Tauri Android debug APK (arm64) | Built, passed the 16 KB page checks, not installed on a phone |
| GPUI and the Bevy game window | Compile-checked only |
| Mac, iOS, Linux, store signing | Not run |

## Staying current

Frameworks and upstream skills change. Each source is pinned to the commit that was reviewed. This compares those commits with today's:

```bash
python skills/rust-app-builder/scripts/check_upstream.py
```

It needs Python 3, calls the GitHub and crates.io APIs, and changes nothing. It uses your GitHub login if the `gh` CLI is signed in, which avoids the low anonymous rate limit. The review steps are in [upstream.md](skills/rust-app-builder/references/upstream.md).

## Credits

The skills were written after studying these ten projects. [upstream.md](skills/rust-app-builder/references/upstream.md) lists what was read, used and left out for each.

- [GeorgeFejer91/tauri-rust-developer-skill](https://github.com/GeorgeFejer91/tauri-rust-developer-skill)
- [leonardomso/rust-skills](https://github.com/leonardomso/rust-skills)
- [nodnarbnitram/claude-code-extensions](https://github.com/nodnarbnitram/claude-code-extensions)
- [pledgeandgrow/pledge-skills](https://github.com/pledgeandgrow/pledge-skills)
- [yetone/native-feel-skill](https://github.com/yetone/native-feel-skill)
- [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit)
- [slint-ui/ai-plugins](https://github.com/slint-ui/ai-plugins)
- [po4yka/rust-skills](https://github.com/po4yka/rust-skills)
- [chrisgliddon/bevy-skills](https://github.com/chrisgliddon/bevy-skills)
- [blacktop/dotfiles](https://github.com/blacktop/dotfiles)

## License

MIT for the work in this repo. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
