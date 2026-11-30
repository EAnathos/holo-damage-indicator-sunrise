# Holo Damage Indicator (Sunrise)

A Sunrise port of [Holo Damage Indicator](https://github.com/tricube3/holo-damage-indicator): a client-side mod that shows customizable, animated damage and healing indicators above entities.

> **Status:** implementation is in progress. Settings, formatting, animations, tracking, and rendering are in place; damage/heal hook wiring is still being finished.

The original mod is MIT licensed and is being ported feature by feature while keeping its copyright notice in [LICENSE](LICENSE). The Sunrise-specific port is licensed under PolyForm Noncommercial 1.0.0. The port keeps the original name; this repository and the Sunrise mod id add the `-sunrise`/`_sunrise` suffix because the original Minecraft Java mod is a separate project.

## Features

- Damage and healing indicators rendered above the affected entity.
- Four animation presets: stationary, rise, arc, and zoom out.
- Configurable damage, critical-damage, and healing text with legacy color codes.
- Damage-source filtering for all sources, players, or damage caused by the local player.
- Client-only settings, shown on the mod's Options → Mods page.

Because Sunrise has no string setting type, the three format templates are edited in `config/holo_damage_indicator_sunrise-client.toml`; the file is generated on first launch and reloaded when changed.

## Multiplayer

This mod is intended to run on the client only. It does not need to be installed on a world or server, and server owners do not control its settings. Follow the server's rules about client modifications.

## Development

- [Development guide](docs/development.md)
- [Architecture notes](docs/architecture.md)
- [Release checklist](docs/release-checklist.md)
- [Contributing](CONTRIBUTING.md)

Build with `cargo sunrise-mod check` and `cargo sunrise-mod build`. The package is written to `target/sunrise-mod/holo_damage_indicator_sunrise.smod`.

## Credits and license

Original mod by [tricube3](https://github.com/tricube3), under the [MIT License](https://github.com/tricube3/holo-damage-indicator/blob/master/LICENSE). Sunrise port by EAnathos.

Sunrise-specific code and documentation are distributed under the [PolyForm Noncommercial License 1.0.0](LICENSE). Original Holo Damage Indicator code and assets remain under the [MIT License](https://github.com/tricube3/holo-damage-indicator/blob/master/LICENSE), with the original notice preserved in [LICENSE](LICENSE).
