#!/usr/bin/env bash
# Monta o pacote tar.gz (Linux ou macOS), extrai-o de novo e confere o bit de execução.
# Uso: bash build/package-unix.sh <linux|macos> <x64|arm64> <binário> <versão> <pasta de saída>
# MAX_BYTES muda o limite de tamanho do binário (padrão: 15 MB; o Linux leva X11, Wayland e acessibilidade).
set -euo pipefail

os=$1
arch=$2
binary=$3
version=$4
max_bytes=${MAX_BYTES:-15728640}
size=$(($(wc -c < "$binary")))
if [ "$size" -gt "$max_bytes" ]; then
  echo "O binário tem $size bytes; o limite é $max_bytes." >&2
  exit 1
fi
mkdir -p "$5"
out=$(cd "$5" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
name="Romodoro-$os-$arch"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

case "$os" in
  linux)
    mkdir -p "$work/stage/$name"
    install -m 755 "$binary" "$work/stage/$name/romodoro"
    install -m 644 "$root/packaging/linux/romodoro.desktop" "$root/packaging/icons/romodoro.png" "$root/LICENSE" "$work/stage/$name/"
    entry=$name
    executable="$name/romodoro"
    ;;
  macos)
    contents="$work/stage/Romodoro.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources" "$work/romodoro.iconset"
    install -m 755 "$binary" "$contents/MacOS/romodoro"
    install -m 644 "$root/LICENSE" "$contents/Resources/LICENSE"
    sed "s/{{VERSION}}/$version/g" "$root/packaging/macos/Info.plist.template" > "$contents/Info.plist"
    plutil -lint "$contents/Info.plist"
    for size in 16 32 128 256 512; do
      sips -z "$size" "$size" "$root/packaging/icons/romodoro.png" --out "$work/romodoro.iconset/icon_${size}x${size}.png" >/dev/null
    done
    iconutil -c icns "$work/romodoro.iconset" -o "$contents/Resources/romodoro.icns"
    # Assinatura ad hoc: sem ela o pacote montado à mão não passa na verificação em Apple Silicon.
    codesign --force --sign - "$work/stage/Romodoro.app"
    entry=Romodoro.app
    executable="Romodoro.app/Contents/MacOS/romodoro"
    ;;
  *)
    echo "Sistema desconhecido: $os" >&2
    exit 2
    ;;
esac

tar -czf "$out/$name.tar.gz" -C "$work/stage" "$entry"

mkdir "$work/check"
tar -xzf "$out/$name.tar.gz" -C "$work/check"
if [ ! -x "$work/check/$executable" ]; then
  echo "Sem bit de execução no pacote: $executable" >&2
  exit 1
fi
if [ "$os" = macos ]; then
  codesign --verify --deep --strict "$work/check/Romodoro.app"
fi

(cd "$out" && shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256")
echo "PASS $name.tar.gz"
