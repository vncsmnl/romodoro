#!/usr/bin/env bash
# Mounts the .dmg, checks the signature, architecture and version, and opens the app copied from it.
# Usage: bash installer/tests/verify-macos-dmg.sh <file.dmg> <x64|arm64> <version>
set -euo pipefail

dmg=$1
case "$2" in x64) expected=x86_64 ;; arm64) expected=arm64 ;; *) echo "Unknown architecture: $2" >&2; exit 2 ;; esac
work=$(mktemp -d)
pid=
cleanup() {
  if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; fi
  hdiutil detach "$work/volume" -force >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT
fail() { echo "$1" >&2; exit 1; }

hdiutil verify -quiet "$dmg"
mkdir "$work/volume"
hdiutil attach "$dmg" -readonly -nobrowse -mountpoint "$work/volume" >/dev/null
[ "$(readlink "$work/volume/Applications")" = /Applications ] || fail "no shortcut to Applications"

# As if dragged to Applications: the app must work outside the volume.
cp -R "$work/volume/Romodoro.app" "$work/"
hdiutil detach "$work/volume" >/dev/null
app="$work/Romodoro.app"
codesign --verify --deep --strict "$app"
[ "$(lipo -archs "$app/Contents/MacOS/romodoro")" = "$expected" ] || fail "the binary is not $expected"
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
[ "$version" = "$3" ] || fail "version in Info.plist: $version"

"$app/Contents/MacOS/romodoro" &
pid=$!
sleep 8
kill -0 "$pid" 2>/dev/null || fail "the app closed on its own"
echo "PASS $(basename "$dmg"): mounts, signature, $expected, version $version, opens"
