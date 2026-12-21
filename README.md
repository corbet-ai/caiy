# caiy

`caiy` is letter `y` (Yard) of family `cai` in `corbet-ai`, the private architect's office of the family: the concepts and the reasons, what was decided and why, and what is still open. Read this repository before working on any repository of the family.

Tools ask for a bucket (kind and tier), never a model. The order and its fill stay in `corbet-ai/cai`, and this yard only records why.

## Build and checks

```sh
CARGO_TARGET_DIR="$PWD/target" cargo test --locked
CARGO_TARGET_DIR="$PWD/target" cargo clippy --locked --all-targets -- -D warnings
CARGO_TARGET_DIR="$PWD/target" cargo fmt --all -- --check
```
