# Development guide

This guide covers the local development workflow for the Sunrise port of Holo Damage Indicator. Player-facing behavior will be described in the [README](../README.md) once the port is implemented.

## Requirements

- Rust and Cargo
- Sunrise's `cargo sunrise-mod` tool

The target Sunrise build is pinned in `sunrise-mod.toml`. The first check fetches the matching SDK into the ignored `.sunrise/` directory.

## Build and check

From the repository root:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
cargo test
```

The build writes the mod package to `target/sunrise-mod/holo_damage_indicator_sunrise.smod`.

The API catalog for the pinned build can be searched with:

```sh
cargo sunrise-mod hooks <term> --all
```

## Project map

```text
src/lib.rs                         Sunrise hooks and registration
src/client.rs                      Client handler for server damage events
src/network.rs                     Raw damage channel and payload codec
src/server.rs                      Server damage/critical observation and delivery
docs/architecture.md               Source mapping, API findings, implementation decisions
assets/holo_damage_indicator_sunrise/lang/  Settings labels and language strings (planned)
page/gallery/                      Registry screenshots
```

The planned source layout is recorded in [architecture.md](architecture.md).

## In-game verification checklist

Use a separate Sunrise launcher instance with the mod enabled. Once the port is implemented, check that:

1. Damage and healing change the number shown above an entity.
2. Damage-source filtering hides only the sources disabled in settings.
3. Text formatting and color codes render as configured.
4. Each animation preset animates and expires with its expected timing.
5. Multiple simultaneous indicators do not overwrite or misplace each other.
6. Critical hits use the bold template when the server mod is present.
7. Indicators stay above their target and disappear cleanly on entity removal, world change, and disconnect.
8. Settings persist and the settings screen labels/tooltips are readable.
9. A client-only install still works in multiplayer, and joining a server without the mod is not refused.
10. With the mod installed on the server, hitting a creature shows its damage number; other players within range see the same hit with their own source filter applied.

Record the Sunrise build and selected settings when reporting a rendering issue.

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit, and pull request conventions.
