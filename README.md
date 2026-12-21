# caiy

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

`caiy` is letter `y` (Yard) of family `cai` in `corbet-ai`, the private architect's office of the family: the concepts and the reasons, what was decided and why, and what is still open. Read this repository before working on any repository of the family.

Tools ask for a bucket (kind and tier), never a model. The order and its fill stay in `corbet-ai/cai`, and this yard only records why.

## Build and checks

```sh
CARGO_TARGET_DIR="$PWD/target" cargo test --locked
CARGO_TARGET_DIR="$PWD/target" cargo clippy --locked --all-targets -- -D warnings
CARGO_TARGET_DIR="$PWD/target" cargo fmt --all -- --check
```

## Commands

Both commands are read-only over `--root <dir>` (default `.`):

- `caiy check --root <dir>` — parses every governed document under `<dir>` strictly. Prints `ok: <N> documents` on success (including `ok: 0 documents` on an empty store) and exits `0`; on error, prints the error naming the offending document stem to stderr and exits non-zero.
- `caiy list --root <dir>` — prints one line per governed document in `caiy::store::collect` order: `<section>/<name>  <sha256>  <bytes>  <description>` (two spaces between columns). Prints nothing and exits `0` on an empty store.

CI runs the yard check (`caiy-yard`) with:

```sh
cargo run --locked -q -- check --root .
```

## Document store

The yard is a document store: every note is a Markdown file with TOML frontmatter under one of three governed folders.

| Folder | What it holds |
|---|---|
| `reasons/` | decisions, dated, and why they were taken |
| `plans/` | what is planned and what is still open |
| `house/` | the generated house conventions, never edited by hand |

A governed document is `<section>/<name>.md`: the file starts with `+++`, TOML fields, a closing `+++`, then the Markdown body.

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | string | yes | document name; equals the file stem, `[a-z0-9_-]+` |
| `description` | string | yes | one-line, non-empty summary |
| `date` | string | no | ISO date `YYYY-MM-DD` |
| `supersedes` | string | no | file stem of the document this one replaces |

Unknown fields are rejected. The library inventory (`caiy::store::collect`) walks the three governed folders and records each document's SHA-256 hex digest and byte count, computed offline by streaming the file.

## Yard layout

The governed folders in this repository:

| Folder | What it holds |
|---|---|
| `reasons/` | dated decision records and the standing letter table |
| `plans/` | what is planned and what is still open |
| `house/` | the generated house conventions (slice 06) |

The generated `house/` tree and `AGENTS.md` arrive in slice 06; this slice seeds only the family's own documents under `reasons/` and `plans/`.

## Releases

`caiy` has a release, built only when a release is dispatched (`cidr` via `.ci/release.toml`), never on a commit: one static x86_64 Linux binary (`caiy-v<version>-x86_64-unknown-linux-musl`), plus `SHA256SUMS` added by promotion.
