# Généré par .github/scripts/package-manifests.sh (SmasBalloon/train) : ne pas modifier à la main.
class Rainhill < Formula
  desc "Jeu incrémental de réseau ferroviaire dans le terminal, de 1825 à demain"
  homepage "https://github.com/SmasBalloon/train"
  version "1.2.0"
  # Licence maison : usage et modifications libres, en terminal uniquement.
  license :cannot_represent

  on_macos do
    on_arm do
      url "https://github.com/SmasBalloon/train/releases/download/v1.2.0/rail-v1.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "b9d80105c9e2eb469a91d038734bb0424196b2a8639590552bd2cb3826543935"
    end
    on_intel do
      url "https://github.com/SmasBalloon/train/releases/download/v1.2.0/rail-v1.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "6701f139ce7accb384b48356b6aee29fb04ca26cb78732ed96e37d99400e8162"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/SmasBalloon/train/releases/download/v1.2.0/rail-v1.2.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "4dfeb54e48d7c22e66824be7f59221dbc5f19deca2068bc9d56a0c021ee48c64"
    end
    on_intel do
      url "https://github.com/SmasBalloon/train/releases/download/v1.2.0/rail-v1.2.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "dd1d8049dcf4d208b02901b13dcec827ddf87ce7e62d645aa3f634e3defda56c"
    end
  end

  def install
    bin.install "rail"
    doc.install "README.md", "LICENSE"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/rail --version")
  end
end
