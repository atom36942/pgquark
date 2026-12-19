# Written by .github/formula.sh at each release.
class Pgquark < Formula
  desc "Fast, safe Postgres client in your browser, from one small binary"
  homepage "https://github.com/atom36942/pgquark"
  version "0.3.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.3.0/pgquark-0.3.0-aarch64-apple-darwin.tar.gz"
      sha256 "f18dda10d1064d9314db33b70c43ffa26d47f280590cca9318b16a11f28f4de4"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.3.0/pgquark-0.3.0-x86_64-apple-darwin.tar.gz"
      sha256 "58c12a9d27b8fc28300c9dac127b3e9a97e7f8f8da9bb8eeb960c4f252116604"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/atom36942/pgquark/releases/download/v0.3.0/pgquark-0.3.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "e53aaad09d17c3fca92d70edf58ce949ee4fe8e05f53c39a5d66acbf5205e446"
    end
    on_intel do
      url "https://github.com/atom36942/pgquark/releases/download/v0.3.0/pgquark-0.3.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "27f0de26be07b6fdeccce3a389f054cd179fe12ee347160adb7e6c6eae3bad9c"
    end
  end

  def install
    bin.install "pgquark"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pgquark --version")
  end
end
