# Changelog

## Unreleased

- Initial crate scaffold (`caiy` binary and library, licence set, documentation); no yard capability yet.
- CI and release declarations for the caiy crate.
- Yard document store: strict frontmatter parsing and SHA-256 inventory (library; CLI follows).
- `caiy check` and `caiy list` commands over the governed yard store, with the `caiy-yard` CI check.
- Generated `house/` tree and `AGENTS.md` from the house conventions; the yard check verifies the generated tree against `house/MANIFEST.toml` (`ckg yard` digests) while `reasons/` and `plans/` stay strict family documents.
- Release build verified end-to-end (deterministic static artifact); release and check documentation completed.
