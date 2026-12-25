#!/usr/bin/env bash
# Builds the deb, rpm and AppImage from target/release/pomofocus.
# Usage, from the repository root: packaging/linux/build.sh <version> <outdir>
set -euo pipefail
export VERSION="$1"
OUT="$(mkdir -p "$2" && cd "$2" && pwd)"
TOOLS="$(mktemp -d)"
trap 'rm -rf "$TOOLS"' EXIT

fetch() { # url sha256 file
  curl -fsSL "$1" -o "$TOOLS/$3"
  echo "$2  $TOOLS/$3" | sha256sum -c -
}
fetch https://github.com/goreleaser/nfpm/releases/download/v2.49.0/nfpm_2.49.0_Linux_x86_64.tar.gz \
  2afaa5ffb5e3493402e31e7c67a5a1fb42133e3f66fc315ca0051934125561c7 nfpm.tgz
fetch https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
  ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 appimagetool
tar xzf "$TOOLS/nfpm.tgz" -C "$TOOLS" nfpm
chmod +x "$TOOLS/appimagetool"

for kind in deb rpm; do
  "$TOOLS/nfpm" package -f packaging/linux/nfpm.yaml -p "$kind" \
    -t "$OUT/pomofocus-$VERSION-linux-x86_64.$kind"
done

APP="$TOOLS/PomoFocus.AppDir"
install -Dm755 target/release/pomofocus "$APP/usr/bin/pomofocus"
install -Dm644 packaging/arch/pomofocus.desktop "$APP/pomofocus.desktop"
install -Dm644 packaging/icons/hicolor/256x256/apps/pomofocus.png "$APP/pomofocus.png"
install -Dm644 LICENSE "$APP/usr/share/licenses/pomofocus/LICENSE"
install -Dm644 assets/fonts/OFL-*.txt -t "$APP/usr/share/licenses/pomofocus/fonts/"
ln -s usr/bin/pomofocus "$APP/AppRun"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 \
  "$TOOLS/appimagetool" "$APP" "$OUT/pomofocus-$VERSION-linux-x86_64.AppImage"
