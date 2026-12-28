set -euo pipefail
mkdir -p pictures

picture() {
  powershell -NoProfile -Command "
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    \$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    \$image = New-Object System.Drawing.Bitmap \$area.Width, \$area.Height
    [System.Drawing.Graphics]::FromImage(\$image).CopyFromScreen(\$area.Location, [System.Drawing.Point]::Empty, \$area.Size)
    \$image.Save('pictures/$1.png')"
}
running() { tasklist | grep -qi lamplight.exe; }

setup=$(ls src-tauri/target/release/bundle/nsis/*.exe)
MSYS2_ARG_CONV_EXCL='*' "$setup" /S
app="$(cygpath "$LOCALAPPDATA")/Lamplight/lamplight.exe"

# Clears the desktop, so that the pictures show the glass over the wallpaper.
powershell -NoProfile -Command "(New-Object -ComObject Shell.Application).MinimizeAll()"

# The first start opens the settings.
"$app" &
sleep 10
running
picture settings

# Starting it again opens the panel.
"$app"
sleep 4
running
picture panel
taskkill //F //IM lamplight.exe
