#!/usr/bin/env bash
# Riempie i modelli di packaging/ con versione e impronte SHA-256 di una release pubblicata.
# Uso: packaging/update-manifests.sh 0.28.0   (scrive i file in packaging/out/)
set -euo pipefail
VER="${1:?versione, per esempio 0.28.0}"
BASE="https://github.com/marcogiannini/dropall/releases/download/v$VER"
OUT="$(dirname "$0")/out"; TMP="$(mktemp -d)"; mkdir -p "$OUT"
fetch() { curl -fsSL -o "$TMP/$1" "$BASE/$1"; }
fetch Dropall-Setup-windows-x86_64.exe
fetch Dropall-macos-universal.app.zip
fetch dropall-linux-x86_64.AppImage
sum() { sha256sum "$TMP/$1" | cut -d' ' -f1; }
size() { stat -c %s "$TMP/$1"; }
fill() {
  sed -e "s/@VERSION@/$VER/g" -e "s/@DATE@/$(date +%F)/g" \
      -e "s/@SHA256_WIN@/$(sum Dropall-Setup-windows-x86_64.exe | tr a-f A-F)/g" \
      -e "s/@SHA256_MAC@/$(sum Dropall-macos-universal.app.zip)/g" \
      -e "s/@SHA256_LINUX@/$(sum dropall-linux-x86_64.AppImage)/g" \
      -e "s/@SIZE_LINUX@/$(size dropall-linux-x86_64.AppImage)/g" "$1" > "$OUT/$(basename "$1")"
}
for f in packaging/winget/*.yaml packaging/homebrew/*.rb packaging/flatpak/*.yml packaging/flatpak/*.xml; do
  fill "$(dirname "$0")/../$f"
done
rm -rf "$TMP"
echo "Pronto: $OUT"
