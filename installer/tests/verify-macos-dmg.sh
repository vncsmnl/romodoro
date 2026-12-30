#!/usr/bin/env bash
# Monta o .dmg, confere a assinatura, a arquitetura e a versão, e abre o app copiado dele.
# Uso: bash installer/tests/verify-macos-dmg.sh <arquivo.dmg> <x64|arm64> <versão>
set -euo pipefail

dmg=$1
case "$2" in x64) expected=x86_64 ;; arm64) expected=arm64 ;; *) echo "Arquitetura desconhecida: $2" >&2; exit 2 ;; esac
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
[ "$(readlink "$work/volume/Applications")" = /Applications ] || fail "sem o atalho para Aplicativos"

# Como quem arrasta para Aplicativos: o app precisa funcionar fora do volume.
cp -R "$work/volume/Romodoro.app" "$work/"
hdiutil detach "$work/volume" >/dev/null
app="$work/Romodoro.app"
codesign --verify --deep --strict "$app"
[ "$(lipo -archs "$app/Contents/MacOS/romodoro")" = "$expected" ] || fail "o binário não é $expected"
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
[ "$version" = "$3" ] || fail "versão no Info.plist: $version"

"$app/Contents/MacOS/romodoro" &
pid=$!
sleep 8
kill -0 "$pid" 2>/dev/null || fail "o app fechou sozinho"
echo "PASS $(basename "$dmg"): monta, assinatura, $expected, versão $version, abre"
