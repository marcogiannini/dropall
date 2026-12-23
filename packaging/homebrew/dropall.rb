# Cask Homebrew. I segnaposto tra @ li riempie packaging/update-manifests.sh.
cask "dropall" do
  version "@VERSION@"
  sha256 "@SHA256_MAC@"

  url "https://github.com/marcogiannini/dropall/releases/download/v#{version}/Dropall-macos-universal.app.zip"
  name "Dropall"
  desc "Universal downloader: video, music, files and torrents"
  homepage "https://github.com/marcogiannini/dropall"

  livecheck do
    url :url
    strategy :github_latest
  end

  app "Dropall.app"

  zap trash: [
    "~/Library/Application Support/dropall",
    "~/Library/Preferences/dropall",
  ]
end
