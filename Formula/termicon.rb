class Termicon < Formula
  desc "Colorful file and folder icons for the macOS terminal"
  homepage "https://github.com/agaafar7/termicon"
  url "https://github.com/agaafar7/termicon/releases/download/v0.2.0/termicon-macOS-universal.tar.gz"
  sha256 "PLACEHOLDER_SHA256" # filled in by scripts/update-tap.sh
  license "MIT"

  depends_on :macos

  def install
    bin.install "termicon"
  end

  test do
    assert_match "termicon v#{version}", shell_output("#{bin}/termicon --version")
  end
end
