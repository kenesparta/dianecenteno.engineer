#!/usr/bin/env bash
# Installs Typst, which nothing else verifies, against a pinned SHA-256.
#
# Dependabot does not update it. To change the version, take the new hash from
# the asset's digest on its GitHub release page.
set -euo pipefail

typst=0.15.1
typst_sha256=a6d077d0a95eed5a2eba715b2dae06be954f624ccbf85758a03f389ded33118c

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

echo "$tools" >> "$GITHUB_PATH"
