# Modified Nimbra Linux ARM64 fork — source and license

Modified by the bbkingisking fork, 20 December 2026: owner-only file
credential storage instead of the Linux keyring, explicit-only sample mode,
native ARM64 tarball and Fedora RPM packaging, and a fork-owned update channel.
On 23 December 2026, added a Linux-specific OpenPGP storage warning: imported
or generated private keys are stored unlocked in owner-only files, not encrypted
by a system keyring. See docs/fork-updates.md.
This release is GPL-3.0-or-later; see LICENSE, APP_STORE_EXCEPTION.md and
docs/license-history/MIT-LICENSE.txt. It comes without warranty.

The exact modified desktop source, including build/installation scripts and
patches, is available without charge from the "Source code" archive alongside
the binary assets of each release:
https://github.com/bbkingisking/nimbra/releases

## Rebuilding and obtaining the source inputs

Use the release's exact tag (linux-v followed by its version), not main.
The release archive includes Cargo.lock, Cargo.toml, build scripts, packaging,
and the patches. For scripts requiring a git checkout, clone the same tag
or initialize a local Git repository from that archive.

- The script scripts/nimbra-core-patch.sh records the exact core source
  revision (currently [7625450c85aae3da59b8073707610da6b8242277](https://github.com/nimbra-mail/core/archive/7625450c85aae3da59b8073707610da6b8242277.tar.gz)); fetch it at https://github.com/nimbra-mail/core and apply
  patches/nimbra-core-no-keyring.patch. The script does both steps.
  Cargo.lock identifies the precise source revision of imap-proto as well.
- scripts/gpui-patch.sh records the exact GPUI and AccessKit (accesskit_unix
  and accesskit_atspi_common), and cosmic-text crates and SHA-256 checksums;
  it downloads their source from https://static.crates.io and applies
  patches/gpui.patch. The remaining Rust dependency source packages are
  identified by name, version, checksum or Git revision in Cargo.lock:
  Cargo fetches those exact source packages with `cargo fetch --locked`.
- For WebKit and the Enchant spellchecker, linux/wpe.lock and
  scripts/wpe-build.sh identify source versions, hashes, compiler options,
  and patches. The WPE binary build source is the upstream
  [wpe-2.54.5-2 tag](https://github.com/nimbra-mail/desktop/tree/wpe-2.54.5-2);
  [WebKit 2.54.5 source](https://wpewebkit.org/releases/wpewebkit-2.54.5.tar.xz)
  and [Enchant 2.3.2 source](https://github.com/AbiWord/enchant/releases/download/v2.3.2/enchant-2.3.2.tar.gz)
  can be downloaded directly. The build also uses [FreeType 2.13.3 headers](https://download.savannah.gnu.org/releases/freetype/freetype-2.13.3.tar.xz) for the COLRv1 emoji fix; FreeType itself remains the system library. The remaining bundled libraries are Ubuntu
  22.04 packages (see the upstream WPE build workflow and Ubuntu source
  package archive at https://launchpad.net/ubuntu/jammy/+source;
  the [ARM64 build record](https://github.com/nimbra-mail/desktop/actions/runs/51517121510/job/159211989958)
  identifies the 24 December 2026 build). The SHA-256-verified WPE bundle
  contains the following additional Ubuntu source packages: [abseil](https://launchpad.net/ubuntu/jammy/+source/abseil),
  [aom](https://launchpad.net/ubuntu/jammy/+source/aom), [gcc-12](https://launchpad.net/ubuntu/jammy/+source/gcc-12) (libatomic),
  [libavif](https://launchpad.net/ubuntu/jammy/+source/libavif), [dav1d](https://launchpad.net/ubuntu/jammy/+source/dav1d),
  [libgav1](https://launchpad.net/ubuntu/jammy/+source/libgav1), [harfbuzz](https://launchpad.net/ubuntu/jammy/+source/harfbuzz),
  [hunspell](https://launchpad.net/ubuntu/jammy/+source/hunspell), [icu](https://launchpad.net/ubuntu/jammy/+source/icu),
  [libjpeg-turbo](https://launchpad.net/ubuntu/jammy/+source/libjpeg-turbo), [libxml2](https://launchpad.net/ubuntu/jammy/+source/libxml2),
  and [libyuv](https://launchpad.net/ubuntu/jammy/+source/libyuv).
  scripts/wpe-build.sh builds the patched WebKit and Enchant rather than
  requiring the precompiled WebKit release.

See docs/platforms.md for the native dependencies. On Linux ARM64:
```sh
scripts/gpui-patch.sh sync
export NIMBRA_WPE_DIR="$(scripts/wpe-build.sh)"
export PKG_CONFIG_PATH="$NIMBRA_WPE_DIR/lib/pkgconfig"
export LD_LIBRARY_PATH="$NIMBRA_WPE_DIR/lib"
NIMBRA_FORK_UPDATES=1 cargo build --locked --release
NIMBRA_BINARY=target/release/nimbra scripts/bundle-linux.sh
```
The tarball includes its install and uninstall scripts. The fork's updater
does not require private signing keys for altered builds of the program.
