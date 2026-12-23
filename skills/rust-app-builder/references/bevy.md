# Games with Bevy 0.20

Source: S4, 32 small skills. Six were read in full for this file; the rest are listed below to open when needed. `templates/game/` tested with bevy 0.20.1.

**Most Bevy code online is for older versions and will not compile.** Check `Cargo.lock` first, and never mix versions.

## Renames that catch everyone

| Old | 0.20 |
|---|---|
| `EventReader` / `EventWriter` | `MessageReader` / `MessageWriter`, `app.add_message` |
| `Trigger<E>`, `On<Add, T>` | `On<E>`, `On<Add<T>>` |
| `Pointer<Click>` | `PointerClick` |
| `Interaction`, old `Button` | `Hovered` + `Pressed`, `ui_widgets::Button` |
| `#import` shaders | WESL `import a::b;` |
| `set_if_neq` on states | `set_if_different` |
| Run conditions `.and()` / `.or()` | `.and_then()` / `.or_else()` |

## Rules

- Movement, physics and rules go in `FixedUpdate`. Input and visuals in `Update`.
- One `Plugin` per feature. Components hold data, systems hold behaviour.
- System order is arbitrary unless you state it, and Bevy does not warn by default. Use `.chain()`, `.before()`, or turn on ambiguity detection in tests.
- `commands` apply later, not on the next line.
- No `unwrap()` in systems. `let Ok(x) = query.single() else { return };`
- `3d` and `2d` no longer include `ui` or `audio`. Ask for them.
- Input read in a fixed step can be missed or doubled. Buffer it.

## Testing

Build a small `App` with only the plugins under test, set `TimeUpdateStrategy::FixedTimesteps(1)`, call `app.update()`. The first update only starts the clock, so do not count it.

## Targets

Windows, Mac, Linux: normal builds. Web: `default-features = false`, `webgl2` and/or `webgpu`, `opt-level = "z"`, assets served beside the page. Android and iOS work, but need a proof on a real phone before you promise them.

## Open for depth

Raw file at the pinned commit (URL pattern in `references/upstream.md`), path `skills/<name>/SKILL.md`: `bevy-ecs-queries`, `bevy-ecs-components`, `bevy-assets`, `bevy-ui`, `bevy-input-actions`, `bevy-physics`, `bevy-audio`, `bevy-animation`, `bevy-cameras`, `bevy-save-load`, `bevy-a11y`, `bevy-porting` (Unity, Godot, Unreal, Phaser), `bevy-migration-0-19-to-0-20`.
