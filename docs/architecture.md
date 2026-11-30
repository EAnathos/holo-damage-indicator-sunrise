# Architecture notes

## Scope and decisions

- This repository ports [tricube3/holo-damage-indicator](https://github.com/tricube3/holo-damage-indicator) to Sunrise. The original source is MIT licensed; its copyright notice is preserved in [LICENSE](../LICENSE). New Sunrise-specific work is licensed under PolyForm Noncommercial 1.0.0.
- Mod side: client only. The server does not install, configure, or enforce the indicators.
- The original Java implementation relies on Fabric/Forge/NeoForge mixins, HologramAPI, and Craft Config Lib. Those do not exist on Sunrise, so behavior is reimplemented with Sunrise hooks, client settings, and rendering APIs rather than by translating Java calls one-to-one.
- Keep timing, formatting, filtering, and animation logic in plain Rust functions and test those without the game. Keep Sunrise event/host calls at the edges.

## Source mapping

The original Java modules and their intended Rust counterparts:

| Original Java | Planned Rust counterpart |
| --- | --- |
| `ModInit`, platform entrypoints | `src/lib.rs` — hook registration and lifecycle |
| `DamageTracker`, `EntityHealthMixin`, `CritMixin` | damage/heal observation module — detect health changes, sources, and critical hits |
| `DamageRenderer` | render module — indicator placement, text, color, and layering |
| `DamageAnimations` | animation module — presets and time-based motion |
| `ComponentUtilsParser` | text formatting module — color codes and component parsing |
| `config/Config` | Sunrise client settings plus a small Rust config adapter |
| `FullbrightState` | render-state helper, only if the pinned API needs it |

Exact module boundaries may change once the pinned SDK's hooks have been inspected.

## Verified SDK behavior

To be filled in during implementation. Use `cargo sunrise-mod hooks <term> --all` against the pinned build in `sunrise-mod.toml` to confirm the available damage, render, settings, and client hooks. Do not assume a NeoForge counterpart exists just because the original mod used it.

## Compatibility notes

- The mod id is `holo_damage_indicator_sunrise`; the original Java mod's id was `holo_damage_indicator`. This avoids colliding with a separately installed Java mod and matches the generator's rule that the id names the project folder, log, and settings.
- The original simulation used Stonecutter for several Minecraft versions. This port targets the single Sunrise build pinned in `sunrise-mod.toml`, and version changes must go through `cargo sunrise-mod pin`.
- No registry dependencies are planned. If a crates.io dependency becomes necessary, commit `Cargo.lock` before releasing.
