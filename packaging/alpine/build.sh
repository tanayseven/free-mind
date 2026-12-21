#!/bin/sh
# Builds the Alpine package inside an Alpine container, then installs it to
# check its shared libraries resolve. The release workflow runs:
#
#   docker run --rm -v "$PWD:/src" -w /src alpine:3.25 sh packaging/alpine/build.sh <version>
#
# Expects chitta-<version>.tar.gz (a `git archive` of the tree) in the
# current directory and writes chitta-<version>-r0-<arch>.apk to dist/.
set -eu

version=$1

# abuild resolves makedepends from the local index, so keep it (no --no-cache).
apk update
apk add alpine-sdk
adduser -D builder
addgroup builder abuild

work=/home/builder/chitta
mkdir -p "$work"
sed "s/{{VERSION}}/$version/" packaging/alpine/APKBUILD >"$work/APKBUILD"
cp "chitta-$version.tar.gz" "$work/"
chown -R builder "$work"
# abuild refuses to run as root. The signing key is throwaway, so users
# install the package with --allow-untrusted; it's only trusted here so
# abuild can index the package it just built.
su builder -c "abuild-keygen -a -n"
# Newer abuild keeps keys in ~/.config/abuild, older in ~/.abuild.
find /home/builder/.config/abuild /home/builder/.abuild -name '*.rsa.pub' -exec cp {} /etc/apk/keys/ \; 2>/dev/null || true
ls /etc/apk/keys/builder-*.rsa.pub >/dev/null
su builder -c "cd $work && abuild checksum && REPODEST=$work/repo abuild -r"

arch=$(apk --print-arch)
mkdir -p dist
apk_file=$(find "$work/repo" -name "chitta-$version-r0.apk")
cp "$apk_file" "dist/chitta-$version-r0-$arch.apk"

apk add --allow-untrusted "dist/chitta-$version-r0-$arch.apk"
missing=$(ldd /usr/bin/chitta | grep 'not found' || true)
if [ -n "$missing" ]; then
	echo "Unresolved libraries:"
	echo "$missing"
	exit 1
fi
