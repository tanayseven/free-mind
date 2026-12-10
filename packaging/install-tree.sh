#!/bin/sh
# Installs a source-built Chitta binary with its desktop entry and icons.
# Used by packages that compile from source instead of repackaging the .deb
# (Alpine, AUR source, Solus, FreeBSD).
#
# Usage: packaging/install-tree.sh <binary> <destdir> <prefix>
#   e.g. packaging/install-tree.sh src-tauri/target/release/chitta "$pkgdir" /usr
set -eu

bin=$1
dest=$2$3
root=$(cd "$(dirname "$0")/.." && pwd)
icons=$root/src-tauri/icons

# BSD install has no -D, so create parent directories first.
put() {
	mkdir -p "$(dirname "$3")"
	install -m "$1" "$2" "$3"
}

put 755 "$bin" "$dest/bin/chitta"
put 644 "$root/packaging/linux/chitta.desktop" "$dest/share/applications/chitta.desktop"
put 644 "$icons/32x32.png" "$dest/share/icons/hicolor/32x32/apps/chitta.png"
put 644 "$icons/64x64.png" "$dest/share/icons/hicolor/64x64/apps/chitta.png"
put 644 "$icons/128x128.png" "$dest/share/icons/hicolor/128x128/apps/chitta.png"
put 644 "$icons/128x128@2x.png" "$dest/share/icons/hicolor/128x128@2/apps/chitta.png"
