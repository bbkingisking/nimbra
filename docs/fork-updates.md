# ARM64 releases from bbkingisking/nimbra

The fork's `nimbra-VERSION-linux-aarch64.tar.gz` checks this repository's latest
stable GitHub Release. Unpack it somewhere you can write, or run its
`install.sh` to install under `~/.local`. Install this fork's tarball once to
switch channels. It stages newer versions and applies them when Nimbra exits.

The updater only accepts the matching ARM64 tarball from a `linux-vX.Y.Z` or `vX.Y.Z`
release in this repo and checks GitHub's asset SHA-256 before unpacking.
No separate signing key or manifest is needed. This trusts anyone who can
publish releases to the fork; the checksum is not an independent signature.
The Fedora RPM remains a manual download and install.

## Private key storage

On Linux the fork retains its no-keyring file credential store. If you choose
to create or import an OpenPGP private key, Nimbra saves the unlocked key in that
store, protected by owner-only permissions (0700 directory, 0600 files), not
by encryption at rest. Import passphrases do not protect the stored copy.
Use encrypted storage and protect backups if you use this functionality.

## Publishing

Use a strictly increasing numeric Cargo version. Push the matching
`linux-vX.Y.Z` tag at a reviewed commit carrying this workflow, then dispatch
it. This tag prefix avoids triggering upstream's macOS and Windows workflows.

```sh
gh workflow run linux.yml --repo bbkingisking/nimbra --ref linux-vX.Y.Z -f publish=true
```

Branch pushes produce CI artifacts only. Publishing checks that the tag matches
Cargo.toml and that the Fedora RPM installs. The workflow uploads the ARM64
tarball and RPM to a draft, then publishes that release as latest. If it stops
after creating the draft, inspect it before publishing or deleting it. The job
does not replace existing releases.
