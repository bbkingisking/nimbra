#!/usr/bin/env bash
# Write the fork's signed ARM64 update manifest. Run with the private key in a temporary file.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $0 ARCHIVE PRIVATE_KEY_PEM PUBLIC_KEY_BASE64" >&2
  exit 2
fi
archive=$1
key_file=$2
public=$3
name=${archive##*/}
[[ $name =~ ^nimbra-([0-9]+\.[0-9]+\.[0-9]+)-linux-aarch64\.tar\.gz$ ]]
version=${BASH_REMATCH[1]}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
openssl pkey -in "$key_file" -pubout -outform DER -out "$work/public.der"
python3 - "$work/public.der" "$public" <<'PY'
import base64, pathlib, sys
expected = bytes.fromhex("302a300506032b6570032100") + base64.b64decode(sys.argv[2], validate=True)
if len(expected) != 44 or pathlib.Path(sys.argv[1]).read_bytes() != expected:
    sys.exit("The signing key does not match NIMBRA_FORK_UPDATE_PUBLIC_KEY.")
PY
sha=$(sha256sum < "$archive")
sha=${sha%% *}
printf 'nimbra-fork-bbkingisking-linux-update\nmachine=aarch64\nversion=%s\nsha256=%s\n' "$version" "$sha" > "$work/message"
openssl pkeyutl -sign -inkey "$key_file" -rawin -in "$work/message" -out "$work/signature"
openssl pkeyutl -verify -pubin -keyform DER -inkey "$work/public.der" -rawin \
  -in "$work/message" -sigfile "$work/signature" >/dev/null
python3 - "$version" "$name" "$sha" "$work/signature" <<'PY'
import base64, json, pathlib, sys
version, name, sha, signature = sys.argv[1:]
base = "https://github.com/bbkingisking/nimbra/releases"
print(json.dumps({
    "version": version,
    "url": f"{base}/download/linux-v{version}/{name}",
    "sha256": sha,
    "notes": f"{base}/tag/linux-v{version}",
    "signature": base64.b64encode(pathlib.Path(signature).read_bytes()).decode(),
}))
PY
