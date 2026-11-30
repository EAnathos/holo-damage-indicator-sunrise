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
| `DamageTracker`, `EntityHealthMixin` | `src/tracker.rs` — health deltas; `src/server.rs` supplies authoritative hits when installed |
| `CritMixin` | `src/server.rs` — `critical_hit` marker matched to the causing player |
| `DamageRenderer` | `src/indicator.rs` — filtering, templates, and spawn jitter; rendering hook in `src/lib.rs` |
| `DamageAnimations` | `src/animation.rs` — presets and tick-based motion |
| `ComponentUtilsParser` | `src/text.rs` — color codes and styled spans |
| `config/Config` | `src/settings.rs` plus `src/formats.rs` |
| No upstream equivalent | `src/network.rs` + `src/client.rs` — optional raw damage channel |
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
- `client_tick_post` advances animations and polls the local player's health. `entity_tick_listened` opts in to `entity_tick_post`, which polls health for other tracked entities where the client exposes it. `living_heal` supplies heal amounts; those are queued because the hook has no host for resolving entity positions. `client_level_unload` and `client_disconnecting` clear transient state.
- `living_damage_post` supplies final health damage on the server. `critical_hit` supplies melee crit markers, `server_tick` flushes queued hits, and `server_stopped` clears them.
- The server sends `holo_damage_indicator_sunrise:damage` as a raw play channel with `PlayerRef::send_payload`; the client reads it in `client_packet`. Raw channels are unnegotiated, so the package stays `side = "client"` and a server install is optional.

## Client API limitations and server assist

The pinned SDK has no client-side damage or critical-hit hook. `living_damage_post`, `living_incoming_damage`, `living_damage_pre`, and `critical_hit` are server-only, and `critical_hit` does not carry a target id even there. The client also keeps health for only the local player; other entities' health reads normally return `None`.

A client-only installation therefore still works from observed local health deltas and `living_heal`:

- Damage from the local player's own health decrease uses `SourceKind::None`, so `SELF` and `PLAYER` filters do not match it. The critical template is unused in that mode.
- Other entities' damage cannot be inferred from client health, and `render_living_pre` exposes only the hurt flash, not an amount.

Installing the same mod on the server restores the missing inputs without requiring clients to change settings:

- `container.health_damage()` matches the original's post-mitigation health delta. Hits that take no health are skipped, just as a zero health delta would be.
- The causing entity id is classified per receiving player into `SourceKind`, which restores the original `SELF` (`you` dealt the damage) and `PLAYER` filters.
- `critical_hit` has no target id; the acting player's id is matched to the next damage event with that cause. This approximates the original's global crit-particle marker and can misattribute simultaneous hits.
- Hits are sent to players tracking the target within 64 blocks, matching the original tracker's radius. Client settings still apply the configured 30-block render distance, filtering, and lifetime.

The client suppresses duplicate local health-delta damage for 20 ticks after a server damage event. Healing still comes from client health deltas and `living_heal`; the server does not send heals.

Remaining differences that need no server data:

- `render_in_front` is stored with the settings but has no effect on GUI text, which has no world-depth test. The original's HologramAPI see-through/occluded passes cannot be reproduced exactly.
- GUI text is projected each frame rather than being a world-space hologram with a fixed spawn point, so a moving target's number follows it instead of staying where it was created.

## Compatibility notes

- The mod id is `holo_damage_indicator_sunrise`; the original Java mod's id was `holo_damage_indicator`. This avoids colliding with a separately installed Java mod and matches the generator's rule that the id names the project folder, log, and settings.
- The original simulation used Stonecutter for several Minecraft versions. This port targets the single Sunrise build pinned in `sunrise-mod.toml`, and version changes must go through `cargo sunrise-mod pin`.
- No registry dependencies are planned. If a crates.io dependency becomes necessary, commit `Cargo.lock` before releasing.
