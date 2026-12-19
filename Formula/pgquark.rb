# Written by .github/formula.sh at each release.
class Pgquark < Formula
  desc "Fast, safe Postgres client in your browser, from one small binary"
  homepage "https://github.com/atom36942/pgquark"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.1.0/pgquark-0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "9a89db878e33e3660485ea37418c58c0c4f05179661d3158aac891bed9f12b4a"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.1.0/pgquark-0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "02d9682c45e2e0ad0cab87354ba7e7e87cebcd67bec550d87dae4b838a7f3cd1"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.1.0/pgquark-0.1.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "6dba3533d8f7934e14edb083486165e76971bd4fd32680eb5f92af30ff98808b"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.1.0/pgquark-0.1.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1f533e451445118ea99ea0626e35aed5d88eff76c9f637b88a50b1fa6cb078b9"
    end
  end

  def install
    bin.install "pgquark"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pgquark --version")
  end
end
