# ARM64 releases from bbkingisking/nimbra

The `nimbra-VERSION-linux-aarch64.tar.gz` build checks this fork's GitHub Releases.
Unpack it somewhere you can write, or run its `install.sh` to install under
`~/.local`. Nimbra checks and stages verified updates, then applies them when it
exits. It does not use the upstream feed, signing key or staged-update directory.
A build made without a fork public key has updates disabled. The Fedora RPM is
still built, but this workflow does not provide a DNF repository or RPM updates.

## One-time release setup

Generate an Ed25519 signing key on a trusted machine. Keep an offline backup;
do not commit the PEM, share it in chat or paste it into a workflow file.

```sh
umask 077
openssl genpkey -algorithm ED25519 -out nimbra-fork-update.pem
openssl pkey -in nimbra-fork-update.pem -pubout -outform DER | tail -c 32 | base64 -w0
```

- In this fork, add the printed public value as the repository Actions variable
  `NIMBRA_FORK_UPDATE_PUBLIC_KEY`.
- Create the `nimbra-release` GitHub environment and add the PEM contents as its
  secret `NIMBRA_FORK_UPDATE_SIGNING_KEY`. Restrict it to trusted version tags
  and require a reviewer if your repository settings support that.
- Rebuild and install the first tarball with the public key configured. Existing
  keyless artifacts cannot bootstrap this trust themselves. Treat a future key
  replacement as a manual reinstall, not a feed-only change.

## Publishing

Use a strictly increasing numeric Cargo version. Push the matching `linux-vX.Y.Z`
tag at the reviewed source commit carrying this workflow, then dispatch it. This
tag prefix does not trigger upstream’s macOS or Windows workflows:

```sh
gh workflow run linux.yml --repo bbkingisking/nimbra --ref linux-vX.Y.Z -f publish=true
```

Branch pushes produce CI artifacts only. Publish requires a version tag matching
Cargo.toml, a passing Fedora RPM install check and matching public/private keys.
The workflow uploads the ARM64 tarball, its signed manifest and the RPM to a
draft, then publishes the complete release. The RPM is a separate manual
download. If publication stops after draft creation, inspect the draft before
publishing or deleting it; the job never replaces an existing release.
