# Release checklist

- [ ] The ported behavior is implemented and reviewed; the README no longer says "scaffold only".
- [ ] Changes are merged to `main` from a topic branch.
- [ ] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [ ] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed.
- [ ] Run the in-game checks listed in [the development guide](development.md), including reset paths.
- [ ] Confirm client-only fallback and optional server-assist multiplayer behavior, including that joining without the mod still works and that damage on creatures appears when the server has the mod.
- [ ] Confirm the PolyForm Noncommercial notice and the original MIT notice/attribution are present in the package.
- [ ] Update version/release notes through Sunrise's release tooling.
- [ ] Verify icon, repository description, registry metadata, and README links.
- [ ] Confirm the published package contains no local SDK or build artifacts.

The first public port version will be `0.1.0`. Hold `1.0.0` until the original feature set and in-game checks are complete.
