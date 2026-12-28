set -euo pipefail
mkdir -p pictures

bundle=src-tauri/target/universal-apple-darwin/release/bundle
volume=$(hdiutil attach -nobrowse "$bundle"/dmg/*.dmg | grep -o '/Volumes/.*')
cp -R "$volume/Lamplight.app" /Applications/
hdiutil detach "$volume"
app=/Applications/Lamplight.app
codesign --verify --deep --strict "$app"
lipo -archs "$app/Contents/MacOS/lamplight"

# The first start opens the settings.
open "$app"
sleep 10
pgrep -x lamplight
screencapture -x pictures/settings.png || true

# Starting it again opens the panel.
"$app/Contents/MacOS/lamplight"
sleep 4
pgrep -x lamplight
screencapture -x pictures/panel.png || true
pkill -x lamplight
