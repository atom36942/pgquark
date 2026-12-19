# Written by .github/formula.sh at each release.
class Pgquark < Formula
  desc "Fast, safe Postgres client in your browser, from one small binary"
  homepage "https://github.com/atom36942/pgquark"
  version "0.2.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.2.0/pgquark-0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "fae7f6b276e5b5b36d1707f061e9d9fc76a2f5a325fadd2d688e87e1d3e9a890"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.2.0/pgquark-0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "418330f0388a3316959c49cd2553a0d68c6f058ffb7dca25887ec788df776ee6"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.2.0/pgquark-0.2.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "085d57dcdbbd4c95d146aac056e27dc8e276dce46abbec93ffd9fc2f3e7a42f4"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.2.0/pgquark-0.2.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "28568153784f26a5c7b472ca131c16d2672e69b60dfeaa3285428dcd63629557"
    end
  end

  def install
    bin.install "pgquark"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pgquark --version")
  end
end
