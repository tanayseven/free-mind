# Homebrew cask, for a tap (e.g. tanayseven/homebrew-tap) or homebrew/cask.
# The release workflow fills in {{VERSION}} and {{SHA256_DMG_UNIVERSAL}}.
cask "chitta" do
  version "{{VERSION}}"
  sha256 "{{SHA256_DMG_UNIVERSAL}}"

  url "https://github.com/tanayseven/chitta/releases/download/v#{version}/Chitta_#{version}_universal.dmg"
  name "Chitta"
  desc "Block distracting websites and stay focused"
  homepage "https://github.com/tanayseven/chitta"

  depends_on macos: ">= :catalina"

  app "Chitta.app"

  # The daemon the app installs on first launch.
  uninstall launchctl: "tech.tanay.chitta.daemon",
            delete:    [
              "/Library/LaunchDaemons/tech.tanay.chitta.daemon.plist",
              "/Library/PrivilegedHelperTools/tech.tanay.chitta.daemon",
            ]

  zap trash: [
    "~/Library/Caches/tech.tanay.chitta",
    "~/Library/WebKit/tech.tanay.chitta",
  ]
end
