# Making a desktop app feel native

Source: R5, distilled from Raycast's rewrite. Its numbers and private macOS calls are that author's findings and were not re-tested here.

## Is the full native-shell route worth it?

Swift/AppKit on Mac, C#/WPF or WinUI on Windows, a WebView for shared UI, Rust core through UniFFI. Use it only if **all** are true: Mac and Windows both matter, native feel is a selling point, 6+ months of runway, someone can write Swift and C#.

- One OS only: build native, skip the WebView.
- Must ship in under 3 months, or an internal tool: Tauri.
- Under about 150 MB memory: Slint, GPUI or native. A WebView plus Node will not fit.

R5 warns against Tauri for this top tier. R1 is built on Tauri. Both are right for different budgets. **Default to Tauri and run the checklist below.** Most "feels like a website" complaints are on it.

## Checklist for any WebView app

Look and input
- [ ] Normal cursor on buttons and rows, not a hand
- [ ] Labels and buttons not text-selectable; content is
- [ ] System font, system accent colour, dark mode follows the OS
- [ ] No browser right-click menu, link previews or page fades
- [ ] No smooth-scroll scripts; reduced motion respected
- [ ] Buttons have a pressed state, not only hover

Windows
- [ ] No white flash: create hidden, show after first paint
- [ ] Remembers size and position, and survives an unplugged monitor
- [ ] Close, minimise, maximise and snapping behave as the OS does
- [ ] Settings is its own window; confirmations use system dialogs
- [ ] Second launch focuses the first (Windows)

Keyboard and access
- [ ] Every action works without a mouse; focus always visible
- [ ] Escape does something sensible; type-ahead in lists
- [ ] Screen reader can name every control; text scaling to 200% holds
- [ ] Hindi, Chinese or Japanese typing composes at the caret

Waiting
- [ ] Under 200 ms: show nothing. Up to 2 s: spinner. Longer: progress and cancel

## Performance

Measure what the user feels: hotkey to window, key press to result. Classify memory as WebView baseline (cannot be cut) or yours (can). Task Manager and Activity Monitor count shared memory several times. Then: destroy rarely used windows, split bundles per window, keep big indexes in Rust and send only rows, batch IPC calls.
