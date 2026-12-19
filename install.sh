#!/bin/sh
# Installs the latest pgquark (or PGQUARK_VERSION=x.y.z) for this Mac or Linux machine:
#   curl -fsSL https://raw.githubusercontent.com/atom36942/pgquark/main/install.sh | sh
# It downloads the release's archive, checks it against the release's SHA256SUMS and puts `pgquark` in
# PGQUARK_INSTALL_DIR, else ~/.local/bin. Nothing else is changed; delete that one file to uninstall.
set -eu

repo="atom36942/pgquark"
dir="${PGQUARK_INSTALL_DIR:-$HOME/.local/bin}"

fail() { echo "pgquark install: $*" >&2; exit 1; }
command -v curl >/dev/null || fail "curl is needed"
command -v tar >/dev/null || fail "tar is needed"

case "$(uname -s)" in
    Darwin) os="apple-darwin" ;;
    Linux) os="unknown-linux-musl" ;;
    *) fail "this script is for macOS and Linux; on Windows download the .zip from https://github.com/$repo/releases/latest" ;;
esac
case "$(uname -m)" in
    arm64 | aarch64) arch="aarch64" ;;
    x86_64 | amd64) arch="x86_64" ;;
    *) fail "no build for $(uname -m): build it with 'cargo install --git https://github.com/$repo'" ;;
esac

version="${PGQUARK_VERSION:-}"
if [ -z "$version" ]; then
    # the latest release's page redirects to its tag
    version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest" | sed 's|.*/tag/v||')"
fi
[ -n "$version" ] || fail "the latest version cannot be found"

name="pgquark-$version-$arch-$os"
base="https://github.com/$repo/releases/download/v$version"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "pgquark install: downloading $name"
curl -fsSL "$base/$name.tar.gz" -o "$work/$name.tar.gz" || fail "$base/$name.tar.gz cannot be downloaded"
curl -fsSL "$base/SHA256SUMS" -o "$work/SHA256SUMS" || fail "the release's SHA256SUMS cannot be downloaded"

expected="$(grep " $name.tar.gz\$" "$work/SHA256SUMS" | cut -d' ' -f1)"
[ -n "$expected" ] || fail "SHA256SUMS has no line for $name.tar.gz"
if command -v sha256sum >/dev/null; then
    actual="$(sha256sum "$work/$name.tar.gz" | cut -d' ' -f1)"
else
    actual="$(shasum -a 256 "$work/$name.tar.gz" | cut -d' ' -f1)"
fi
[ "$actual" = "$expected" ] || fail "the download does not match its checksum; nothing was installed"

tar -xzf "$work/$name.tar.gz" -C "$work"
mkdir -p "$dir"
install -m 755 "$work/$name/pgquark" "$dir/pgquark"
echo "pgquark install: installed $dir/pgquark ($version)"

case ":$PATH:" in
    *":$dir:"*) echo "pgquark install: run it with: pgquark postgresql://user@host:5432/database" ;;
    *) echo "pgquark install: $dir is not on your PATH; add this line to your shell's profile (~/.zshrc or ~/.bashrc), then open a new terminal:"
       echo "    export PATH=\"$dir:\$PATH\"" ;;
esac
