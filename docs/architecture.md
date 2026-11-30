# Architecture notes

## Scope and decisions

- This repository ports [tricube3/holo-damage-indicator](https://github.com/tricube3/holo-damage-indicator) to Sunrise. The original source is MIT licensed; its copyright notice is preserved in [LICENSE](../LICENSE). New Sunrise-specific work is licensed under PolyForm Noncommercial 1.0.0.
- Mod side: client only. The server does not install, configure, or enforce the indicators.
- The original Java implementation relies on Fabric/Forge/NeoForge mixins, HologramAPI, and Craft Config Lib. Those do not exist on Sunrise, so behavior is reimplemented with Sunrise hooks, client settings, and rendering APIs rather than by translating Java calls one-to-one.
- Keep timing, formatting, filtering, and animation logic in plain Rust functions and test those without the game. Keep Sunrise event/host calls at the edges.

## Source mapping

The original Java modules and their intended Rust counterparts:

| Original Java | Rust counterpart |
| --- | --- |
| `ModInit`, platform entrypoints | `src/lib.rs` — hook registration and lifecycle |
| `DamageTracker`, `EntityHealthMixin`, `CritMixin` | `src/tracker.rs` — health deltas, source role, and crit markers |
| `DamageRenderer` | `src/indicator.rs` — filtering, templates, and spawn jitter; rendering hook in `src/lib.rs` |
| `DamageAnimations` | `src/animation.rs` — presets and tick-based motion |
| `ComponentUtilsParser` | `src/text.rs` — color codes and styled spans |
| `config/Config` | `src/settings.rs` plus `src/formats.rs` |
| `FullbrightState` | Not ported: the original flag was never read |

## Verified SDK behavior

For the pinned build in `sunrise-mod.toml`:

- Client settings are registered with `SettingSpec` in `Hooks::register` and read with `ClientHost::setting_bool`, `setting_choice`, and `setting_f64`. Sunrise has no integer or string setting kind (SDK `content/mod_settings.rs:116-276`, `host/config.rs:180-205`).
- Integer options are registered as ranges with `step = 1.0` and rounded back to integers when read.
- The three format strings cannot be Options-page settings. They are read from a generated client TOML config, `config/holo_damage_indicator_sunrise-client.toml`, via `register_configs`, `config_loading`, and `config_reloading`. Reloading is mtime-polled by the game.
- Setting keys must be lowercase ASCII with `_`, `-`, `.`, or digits and at most 64 bytes. Label and tooltip strings are translation keys under `assets/holo_damage_indicator_sunrise/lang/en_us.json`.
- Indicator drawing uses a mod-owned GUI layer: `register_gui_layers` adds `holo_damage_indicator_sunrise:indicators`, and `gui_layer_draw` receives a `DrawContext` for that layer.
- `ClientHost::project` converts an entity-space anchor to NDC; the GUI layer converts that to pixels with its own size. `ClientHost::camera` supplies the position used for distance culling.
- `DrawContext::text_scaled` preserves per-span ARGB colors, alpha fade, scale, and the shadow flag. Bold is approximated with a half-pixel second pass. A text background uses `DrawContext::fill`.
- GUI text has no world-depth test. The projected-HUD route therefore cannot reproduce HologramAPI occlusion when `render_in_front` is disabled; the layer is placed above all HUD layers. World-space `WorldDrawContext::name_tag` would give depth/see-through behavior but cannot apply the configured scale, so it was not chosen.

Damage, heal, and critical-hit hooks still need to be selected from the pinned hook catalog before wiring observation into `src/lib.rs`. Do not assume a NeoForge counterpart exists just because the original mod used it.

## Compatibility notes

- The mod id is `holo_damage_indicator_sunrise`; the original Java mod's id was `holo_damage_indicator`. This avoids colliding with a separately installed Java mod and matches the generator's rule that the id names the project folder, log, and settings.
- The original simulation used Stonecutter for several Minecraft versions. This port targets the single Sunrise build pinned in `sunrise-mod.toml`, and version changes must go through `cargo sunrise-mod pin`.
- No registry dependencies are planned. If a crates.io dependency becomes necessary, commit `Cargo.lock` before releasing.
