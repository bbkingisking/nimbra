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
if [ "$previous" = linux-v0.1.87 ]; then test "$digest" = 5eeb43e6c1263c94dc053b3c7461867bb7c84da0769c9cc7a1bc2a1fedd41fa9; fi
if [ "$previous" = linux-v0.1.88 ]; then test "$digest" = b0e38d9fa66abf2155431e87fe7d9c690c151de5201d6fe935e4487fcd6985f2; fi
if [ "$previous" = linux-v0.1.89 ]; then test "$digest" = ccbbd1d3b2c85b5e6548558b68193ebfe2a9d6c29af935770b704094e9ff2a3c; fi
if [ "$previous" = linux-v0.1.90 ]; then test "$digest" = fd7994ae3f7b211a1b2b3ff2bb35a74b6fe9fc3c06754b7be05334614582cd7f; fi
if [ "$previous" = linux-v0.1.91 ]; then test "$digest" = b5f99a9c177a573a2fe30d76883156f686a7da8e07bb2b5e23c2ea334c04f130; fi
if [ "$previous" = linux-v0.1.93 ]; then test "$digest" = 362016c1126886a97d8a78f84391f52f455bd9457675d1f5e707cd188f125ff7; fi
curl -fsSL --retry 2 "https://github.com/bbkingisking/nimbra/releases/download/$previous/$name" -o "$work/old.tar.gz"
echo "$digest  $work/old.tar.gz" | sha256sum -c -
mkdir "$work/old" "$work/staged"
tar -xzf "$work/old.tar.gz" --strip-components=1 -C "$work/old"
tar -xzf "$new_archive" --strip-components=1 -C "$work/staged"
# Real old installer in a disposable non-default prefix; never modify a user's launcher.
mkdir -p "$work/home" "$work/config" "$work/data" "$work/cache" "$work/runtime"
chmod 700 "$work/runtime"
export HOME="$work/home" XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache" XDG_RUNTIME_DIR="$work/runtime"
export PREFIX="$work/installed"
bash "$work/old/install.sh"
launcher="$PREFIX/share/applications/com.riangle.nimbra.desktop"
grep -Fx "Exec=$PREFIX/bin/nimbra %u" "$launcher"
printf '\n# CI synthetic customized launcher\n' >>"$launcher"
cp "$launcher" "$work/launcher-before.desktop"
curl -fsSL --retry 2 "https://raw.githubusercontent.com/bbkingisking/nimbra/$base/src/update_linux.rs" -o "$work/old-update.rs"
python3 - "$work/old-update.rs" "$work/swap.sh" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
[m]=re.findall(r'const SWAP_TARBALL: &str = r#"(.*?)"#;',s,re.S)
open(sys.argv[2],"w").write(m)
PY
new_bin=$(sha256sum "$work/staged/bin/nimbra" | cut -d' ' -f1)
new_helper=$(sha256sum "$work/staged/bin/nimbra-mcp" | cut -d' ' -f1)
new_glue=$(sha256sum "$work/staged/lib/nimbra/libnimbra_wpe.so" | cut -d' ' -f1)
(sleep 0.01) & exited=$!; wait "$exited"
sh "$work/swap.sh" "$exited" "$work/staged" "$PREFIX/bin/nimbra" 0
test "$(sha256sum "$PREFIX/bin/nimbra" | cut -d' ' -f1)" = "$new_bin"
test "$(sha256sum "$PREFIX/lib/nimbra/libnimbra_wpe.so" | cut -d' ' -f1)" = "$new_glue"
test ! -e "$PREFIX/lib/nimbra.old"
test ! -e "$work/staged/bin"
cmp "$launcher" "$work/launcher-before.desktop"
echo "Previous $previous swap installed exact new binary and glue; customized launcher unchanged"
# Native runner uses the default sandbox; if unavailable, fail rather than claim sandbox coverage.
python3 "$(dirname "$0")/check-renderer.py" "$PREFIX/bin/nimbra"

# Test an intentional launcher refresh in the same disposable prefix, not automatic updating.
mkdir "$work/refresh"
tar -xzf "$new_archive" --strip-components=1 -C "$work/refresh"
bash "$work/refresh/install.sh"
grep -Fx "Actions=new-message;" "$launcher"
grep -Fx "[Desktop Action new-message]" "$launcher"
grep -Fx "Exec=$PREFIX/bin/nimbra %u" "$launcher"
grep -Fx "Exec=$PREFIX/bin/nimbra mailto:" "$launcher"
test "$(grep -c '^Exec=' "$launcher")" = 2
test "$(sha256sum "$PREFIX/bin/nimbra" | cut -d' ' -f1)" = "$new_bin"
test "$(sha256sum "$PREFIX/bin/nimbra-mcp" | cut -d' ' -f1)" = "$new_helper"
"$PREFIX/bin/nimbra-mcp" --version | grep -E '^nimbra-mcp [0-9]+\.[0-9]+\.[0-9]+ \(protocol [0-9]+\)$'
echo "Same-prefix installer refresh writes both exact launcher Exec targets and installs the matching helper; no live dock test"
