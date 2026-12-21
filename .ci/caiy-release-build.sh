#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
# The files of a caiy release, made by the release run (`cidr release build`; the tests ran on the commit): one static
# x86_64 Linux binary (musl) named caiy-v<version>-x86_64-unknown-linux-musl. The version and the output directory
# come from the release run; promotion adds SHA256SUMS.
#
# This crate is pure Rust (no C code), so plain `cargo build` produces the musl target; no zigbuild is needed.
set -euo pipefail
umask 022
: "${CIDR_RELEASE_DIR:?run by cidr release build}"
: "${CIDR_RELEASE_VERSION:?run by cidr release build}"
target=x86_64-unknown-linux-musl
root=$(git rev-parse --show-toplevel)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$root" archive HEAD | tar -x -C "$work"
cd "$work"
export CARGO_TARGET_DIR="$work/target"
export CARGO_NET_GIT_FETCH_WITH_CLI=true

sysroot=$(rustc --print sysroot)
cargo_home=${CARGO_HOME:-$HOME/.cargo}
# Build paths end up in panic messages: map every local prefix to a neutral one, so the binary names no machine.
remap=(--remap-path-prefix="$work=/src" --remap-path-prefix="$sysroot=/rustc")
for src in "$cargo_home"/registry/src/*/ "$cargo_home"/git/checkouts/; do
  if [ -d "$src" ]; then
    remap+=(--remap-path-prefix="${src%/}=/cargo")
  fi
done
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C strip=symbols ${remap[*]}"
cargo build --locked --release --target "$target"

out="$CIDR_RELEASE_DIR/caiy-v${CIDR_RELEASE_VERSION}-$target"
install -m 0755 "$CARGO_TARGET_DIR/$target/release/caiy" "$out"
# The release must be a static binary that runs anywhere, and it must answer with the released version.
file -b "$out" | grep -q 'static' || { echo "caiy is not statically linked: $(file -b "$out")" >&2; exit 1; }
[ "$(env -i "$out" --version)" = "caiy $CIDR_RELEASE_VERSION" ] || { echo "caiy --version does not name $CIDR_RELEASE_VERSION" >&2; exit 1; }
if grep -a -q -E "$work|$cargo_home|$sysroot" "$out"; then
  echo "a build path is left in the binary" >&2
  exit 1
fi
