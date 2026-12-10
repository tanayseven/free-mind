#!/usr/bin/env bash
# Regenerates every app icon from assets/logo/chitta.png: two logos side by
# side on a dark background, dim (left, "off") and glowing (right, "on").
#
# Each logo is cut out with the same square at the same offset, so the tray
# icon doesn't move when it switches between them. The background becomes
# transparent: outside the brain, brightness becomes opacity (which keeps the
# glow); inside the outline the brain stays solid.
#
#   App bundle icons, favicon, Android launcher: "on" on a dark rounded square
#   Tray / window: "on" while a focus session runs, "off" otherwise
#   Android status bar and Quick Settings tile: the outline in white
#
# Every PNG is written as PNG32 so it keeps its alpha channel (ImageMagick
# would otherwise save a white-on-transparent icon as plain grayscale).
#
# Requires ImageMagick 7 (`magick`) and the frontend's Tauri CLI.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
source_png="$root/assets/logo/chitta.png"
icons="$root/src-tauri/icons"
static="$root/frontend/static"
res="$root/src-tauri/gen/android/app/src/main/res"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# 620px squares around each logo; the right one is 719px further along.
magick "$source_png" -crop 620x620+220+84 +repage "$tmp/off-bg.png"
magick "$source_png" -crop 620x620+939+84 +repage "$tmp/on-bg.png"

# cutout name stroke-threshold: writes $tmp/name.png (transparent).
cutout() {
	local n="$1" bg="$tmp/$1-bg.png"
	# The brain's inside: whatever a flood from the corner can't reach once
	# the outline is thickened, shrunk back afterwards.
	magick "$bg" -colorspace gray -threshold "$2%" -morphology Dilate Disk:10 \
		-fill gray50 -draw "color 0,0 floodfill" \
		-fill white +opaque gray50 -fill black -opaque gray50 \
		-morphology Erode Disk:11 -blur 0x1 "$tmp/$n-inside.png"
	magick "$bg" -fx "min(1,max(0,(max(max(r,g),b)-0.1)/0.4))" -colorspace gray "$tmp/$n-glow.png"
	magick "$tmp/$n-glow.png" "$tmp/$n-inside.png" -compose Lighten -composite "$tmp/$n-alpha.png"
	# Outside: undo the darkening by the background, so the glow keeps its colour.
	magick "$bg" "$tmp/$n-alpha.png" -channel RGB -fx "v.r>0.004 ? min(1,u/v.r) : 0" +channel "$tmp/$n-unpre.png"
	magick "$tmp/$n-unpre.png" "$bg" "$tmp/$n-inside.png" -compose Over -composite "$tmp/$n-rgb.png"
	magick "$tmp/$n-rgb.png" "$tmp/$n-alpha.png" -alpha off -compose CopyOpacity -composite "$tmp/$n.png"
}
cutout off 15
cutout on 22

# Tray / window status icons: name:logo.
rm -rf "$icons/status"
mkdir -p "$icons/status"
for entry in focus:on idle:off; do
	magick "$tmp/${entry#*:}.png" -filter Lanczos -resize 64x64 "PNG32:$icons/status/${entry%%:*}.png"
done

# App icon: the glowing logo on the artwork's dark background, in a rounded
# square with the margin macOS expects.
magick -size 1024x1024 xc:none -fill 'srgb(4,0,20)' \
	-draw "roundrectangle 100,100 923,923 185,185" \
	\( "$tmp/on.png" -filter Lanczos -resize 700x700 \) -gravity center -composite \
	"$tmp/app.png"
(cd "$root/src-tauri" && ../frontend/node_modules/.bin/tauri icon "$tmp/app.png")

# Favicon.
magick "$tmp/app.png" -filter Lanczos -resize 32x32 "$static/favicon.png"
magick "$tmp/app.png" -filter Lanczos -resize 180x180 "$static/apple-touch-icon.png"

if [ -d "$res" ]; then
	# Android adaptive launcher icon: the system masks it to its own shape, so
	# the background is the artwork's colour and the foreground is the logo
	# alone, inside the 66/108 safe zone.
	cat >"$res/values/ic_launcher_background.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<resources>
  <color name="ic_launcher_background">#040014</color>
</resources>
XML
	for density in mdpi:108 hdpi:162 xhdpi:216 xxhdpi:324 xxxhdpi:432; do
		size="${density#*:}"
		logo=$((size * 60 / 100))
		magick -size "${size}x${size}" xc:none \( "$tmp/on.png" -filter Lanczos -resize "${logo}x${logo}" \) \
			-gravity center -composite "PNG32:$res/mipmap-${density%%:*}/ic_launcher_foreground.png"
	done

	# Status bar / Quick Settings tile icon: white outline from the dim logo's strokes.
	magick "$tmp/off-bg.png" -colorspace gray -level 12%,40% "$tmp/stroke-alpha.png"
	magick "$tmp/stroke-alpha.png" -background white -alpha shape \
		-trim +repage -gravity center -background none -extent '%[fx:max(w,h)*1.08]x%[fx:max(w,h)*1.08]' \
		"PNG32:$tmp/stat.png"
	for density in mdpi:24 hdpi:36 xhdpi:48 xxhdpi:72 xxxhdpi:96; do
		mkdir -p "$res/drawable-${density%%:*}"
		magick "$tmp/stat.png" -filter Lanczos -resize "${density#*:}x${density#*:}" \
			"PNG32:$res/drawable-${density%%:*}/ic_stat_chitta.png"
	done
fi
