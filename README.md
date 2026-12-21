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

## Releases

`caiy` has a release, built only when a release is dispatched (`cidr` via `.ci/release.toml`), never on a commit: one static x86_64 Linux binary (`caiy-v<version>-x86_64-unknown-linux-musl`), plus `SHA256SUMS` added by promotion.
