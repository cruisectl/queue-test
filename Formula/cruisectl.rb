class Cruisectl < Formula
  desc "Terminal UI for Jira, GitHub and coding agents"
  homepage "https://github.com/cruisectl/cruisectl"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.2/cruisectl-aarch64-apple-darwin.tar.gz"
      sha256 "53271832ae89d2d5e82e079c51b343f1fd949aadd4913c5e406061e69f6b7923"
    end
    on_intel do
      depends_on arch: :arm64
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.2/cruisectl-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0acfcd954d870b9bf957dcb74eab58864d83ce814310afb3ffde74f8c82f52cf"
    end
    on_intel do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.2/cruisectl-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "b6503b437921a33c5a1f64e6ba662711b78d63721ff9456e1521e77731d8e040"
    end
  end

  def install
    bin.install "cruisectl"
    prefix.install "THIRD-PARTY-LICENSES.txt"
  end

  def caveats
    on_linux do
      <<~EOS
        Agents need the package bubblewrap in version 0.8 or newer. Get it from your
        system, not from Homebrew, because some systems only let their own one work.
      EOS
    end
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/cruisectl --version")
  end
end
