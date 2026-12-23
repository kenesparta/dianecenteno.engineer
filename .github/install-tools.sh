#!/usr/bin/env bash
# Installs the build tools that nothing else verifies, each against a pinned
# SHA-256: Typst, and wasm-opt, which cargo-leptos would otherwise download and
# run unchecked. cargo-leptos uses the one on PATH.
#
# Dependabot does not update these. To change a version, take the new hash from
# the asset's digest on its GitHub release page.
set -euo pipefail

typst=0.15.1
typst_sha256=a6d077d0a95eed5a2eba715b2dae06be954f624ccbf85758a03f389ded33118c

# The version cargo-leptos asks for: check it when cargo-leptos is updated.
binaryen=version_123
binaryen_sha256=e959f2170af4c20c552e9de3a0253704d6a9d2766e8fdb88e4d6ac4bae9388fe

tools="$RUNNER_TEMP/tools"
mkdir -p "$tools"
cd "$RUNNER_TEMP"

fetch() { # <file> <sha256> <url>
  curl --fail --silent --show-error --location --retry 3 --proto '=https' --output "$1" "$3"
  echo "$2  $1" | sha256sum --check -
}

fetch typst.tar.xz "$typst_sha256" \
  "https://github.com/typst/typst/releases/download/v$typst/typst-x86_64-unknown-linux-musl.tar.xz"
tar -xJf typst.tar.xz -C "$tools" --strip-components=1 typst-x86_64-unknown-linux-musl/typst

fetch binaryen.tar.gz "$binaryen_sha256" \
  "https://github.com/WebAssembly/binaryen/releases/download/$binaryen/binaryen-$binaryen-x86_64-linux.tar.gz"
tar -xzf binaryen.tar.gz -C "$tools" --strip-components=2 "binaryen-$binaryen/bin/wasm-opt"

echo "$tools" >> "$GITHUB_PATH"
