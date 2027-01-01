class Cruisectl < Formula
  desc "Terminal UI for Jira, GitHub and coding agents"
  homepage "https://github.com/cruisectl/cruisectl"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.1/cruisectl-aarch64-apple-darwin.tar.gz"
      sha256 "00621aad2a5e2d3624f45d863bcfa5a0e9dc4a775a774eac87c2d435cdf6e20f"
    end
    on_intel do
      depends_on arch: :arm64
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.1/cruisectl-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "73c6d52ee090dec36686067b07ab7d9f2bcc13d8b14de65cb4c1fcd95cf5a0c3"
    end
    on_intel do
      url "https://github.com/cruisectl/queue-test/releases/download/v0.1.1/cruisectl-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "15ac1f9df70f8221d3e0124fb8c94be72c5dc775ba2d73aaca31e12df6c6ea2c"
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
