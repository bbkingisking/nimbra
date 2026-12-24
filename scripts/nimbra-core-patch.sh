#!/usr/bin/env bash
# Materialize the exact GPL-licensed upstream core before Cargo or packaging.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
rev=2f6a83ee4d8f147be4dca65c3d7b900d45f0c02c
patch="$root/patches/nimbra-core-no-keyring.patch"
tree="$root/third_party/nimbra-core"
stamp="$rev $(git hash-object "$patch")"
if [[ -f "$tree/.fork-stamp" && $(cat "$tree/.fork-stamp") == "$stamp" ]]; then
  exit
fi
mkdir -p "$root/third_party"
scratch=$(mktemp -d "$root/third_party/.nimbra-core.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
git init -q "$scratch"
git -C "$scratch" -c core.hooksPath=/dev/null fetch --no-tags --depth=1 https://github.com/nimbra-mail/core.git "$rev"
test "$(git -C "$scratch" rev-parse FETCH_HEAD)" = "$rev"
git -C "$scratch" -c core.hooksPath=/dev/null checkout --quiet --detach "$rev"
git -C "$scratch" apply --whitespace=nowarn "$patch"
mkdir "$scratch/materialized"
mv "$scratch/crates" "$scratch/vendor" "$scratch/Cargo.toml" "$scratch/Cargo.lock" "$scratch/LICENSE" "$scratch/materialized/"
printf '%s\n' "$stamp" > "$scratch/materialized/.fork-stamp"
rm -rf "$tree"
mv "$scratch/materialized" "$tree"
