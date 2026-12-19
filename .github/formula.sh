#!/bin/sh
# Prints the Homebrew formula for a release from its SHA256SUMS: `.github/formula.sh 0.2.0 dist/SHA256SUMS > Formula/pgquark.rb`.
# The release job writes it after publishing, so `brew install` always gets the latest release.
set -eu
version="$1"
sums="$2"
sum() { grep " pgquark-$version-$1.tar.gz\$" "$sums" | cut -d' ' -f1; }
base="https://github.com/atom36942/pgquark/releases/download/v$version/pgquark-$version"
cat <<EOF
# Written by .github/formula.sh at each release.
class Pgquark < Formula
  desc "Fast, safe Postgres client in your browser, from one small binary"
  homepage "https://github.com/atom36942/pgquark"
  version "$version"
  license "MIT"

  on_macos do
    on_arm do
      url "$base-aarch64-apple-darwin.tar.gz"
      sha256 "$(sum aarch64-apple-darwin)"
    end
    on_intel do
      url "$base-x86_64-apple-darwin.tar.gz"
      sha256 "$(sum x86_64-apple-darwin)"
    end
  end

  on_linux do
    on_arm do
      url "$base-aarch64-unknown-linux-musl.tar.gz"
      sha256 "$(sum aarch64-unknown-linux-musl)"
    end
    on_intel do
      url "$base-x86_64-unknown-linux-musl.tar.gz"
      sha256 "$(sum x86_64-unknown-linux-musl)"
    end
  end

  def install
    bin.install "pgquark"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pgquark --version")
  end
end
EOF
