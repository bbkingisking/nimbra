#!/usr/bin/env bash
# Exercise the exact previous tag's swap routine on real archives, before publishing.
set -euo pipefail
new_archive=$(realpath "$1")
previous=$2
base=$3
[[ "$previous" =~ ^linux-v[0-9]+\.[0-9]+\.[0-9]+$ && "$base" =~ ^[0-9a-f]{40}$ ]]
version=${previous#linux-v}
name="nimbra-$version-linux-aarch64.tar.gz"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fsSL --retry 2 "https://api.github.com/repos/bbkingisking/nimbra/releases/tags/$previous" -o "$work/release.json"
digest=$(python3 - "$work/release.json" "$previous" "$name" <<'PY'
import json,re,sys
x=json.load(open(sys.argv[1]));assert x["tag_name"]==sys.argv[2] and not x["draft"] and not x["prerelease"]
[a]=[a for a in x["assets"] if a["name"]==sys.argv[3] and a["state"]=="uploaded"]
assert a["browser_download_url"]=="https://github.com/bbkingisking/nimbra/releases/download/"+sys.argv[2]+"/"+sys.argv[3]
assert re.fullmatch(r"sha256:[0-9a-f]{64}",a["digest"])
print(a["digest"][7:])
PY
)
if [ "$previous" = linux-v0.1.85 ]; then test "$digest" = 039f2106be650441e9734aad4a8014207ee5f2fb731f8ecb8c6de7688909421b; fi
if [ "$previous" = linux-v0.1.86 ]; then test "$digest" = 2ba5e9fca3038dd60fd092ee8731a3d06a7f71b0d69f13fb11534ec82b19ad3b; fi
curl -fsSL --retry 2 "https://github.com/bbkingisking/nimbra/releases/download/$previous/$name" -o "$work/old.tar.gz"
echo "$digest  $work/old.tar.gz" | sha256sum -c -
mkdir "$work/old" "$work/staged"
tar -xzf "$work/old.tar.gz" --strip-components=1 -C "$work/old"
tar -xzf "$new_archive" --strip-components=1 -C "$work/staged"
curl -fsSL --retry 2 "https://raw.githubusercontent.com/bbkingisking/nimbra/$base/src/update_linux.rs" -o "$work/old-update.rs"
python3 - "$work/old-update.rs" "$work/swap.sh" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
[m]=re.findall(r'const SWAP_TARBALL: &str = r#"(.*?)"#;',s,re.S)
open(sys.argv[2],"w").write(m)
PY
new_bin=$(sha256sum "$work/staged/bin/nimbra" | cut -d' ' -f1)
new_glue=$(sha256sum "$work/staged/lib/nimbra/libnimbra_wpe.so" | cut -d' ' -f1)
(sleep 0.01) & exited=$!; wait "$exited"
sh "$work/swap.sh" "$exited" "$work/staged" "$work/old/bin/nimbra" 0
test "$(sha256sum "$work/old/bin/nimbra" | cut -d' ' -f1)" = "$new_bin"
test "$(sha256sum "$work/old/lib/nimbra/libnimbra_wpe.so" | cut -d' ' -f1)" = "$new_glue"
test ! -e "$work/old/lib/nimbra.old"
test ! -e "$work/staged/bin"
echo "Previous $previous swap installed exact new binary and glue"
# Native runner uses the default sandbox; if unavailable, fail rather than claim sandbox coverage.
python3 "$(dirname "$0")/check-renderer.py" "$work/old/bin/nimbra"
