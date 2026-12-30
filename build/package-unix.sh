#!/usr/bin/env bash
# Monta os pacotes de Linux (tar.gz, .deb e .rpm) ou macOS (tar.gz e .dmg), cada um com o seu .sha256.
# Uso: bash build/package-unix.sh <linux|macos> <x64|arm64> <binário> <versão> <pasta de saída>
# MAX_BYTES muda o limite de tamanho do binário (padrão: 15 MB; o Linux leva X11, Wayland e acessibilidade).
# No Linux precisa de dpkg-deb e rpmbuild (pacote `rpm` no Debian e no Ubuntu).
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
umask 022

build_deb() {
  local deb_arch package="$work/deb"
  case "$arch" in x64) deb_arch=amd64 ;; arm64) deb_arch=arm64 ;; esac
  mkdir -p "$package/DEBIAN" "$package/usr/share/doc/romodoro"
  cp -a "$work/usr" "$package/"
  # O Debian guarda a licença em doc/<pacote>/copyright.
  rm -r "$package/usr/share/licenses"
  install -m 644 "$root/LICENSE" "$package/usr/share/doc/romodoro/copyright"
  sed -e "s/{{VERSION}}/$version/" -e "s/{{ARCH}}/$deb_arch/" \
    -e "s/{{SIZE_KB}}/$(du -sk "$package/usr" | cut -f1)/" \
    "$root/packaging/linux/control.template" > "$package/DEBIAN/control"
  # xz: qualquer dpkg lê; o zstd, padrão do Ubuntu, não.
  dpkg-deb --root-owner-group -Zxz --build "$package" "$out/$name.deb"
}

build_rpm() {
  local rpm_arch
  case "$arch" in x64) rpm_arch=x86_64 ;; arm64) rpm_arch=aarch64 ;; esac
  mkdir -p "$work/rpm-root"
  cp -a "$work/usr" "$work/rpm-root/"
  rpmbuild -bb --quiet --target "$rpm_arch-linux" \
    --define "_topdir $work/rpm" --define "app_version $version" --define "app_root $work/rpm-root" \
    "$root/packaging/linux/romodoro.spec"
  cp "$work/rpm/RPMS/$rpm_arch/"*.rpm "$out/$name.rpm"
}

build_dmg() {
  local try
  mkdir "$work/dmg"
  cp -R "$work/stage/Romodoro.app" "$work/dmg/"
  ln -s /Applications "$work/dmg/Applications"
  # O hdiutil às vezes falha com "Resource busy" nos executores do GitHub.
  # ULMO (lzma) exige macOS 10.15; o app já exige o 11.
  for try in 1 2 3 4; do
    hdiutil create -volname Romodoro -srcfolder "$work/dmg" -fs HFS+ -format ULMO -ov "$out/$name.dmg" && return
    sleep $((try * 3))
  done
  return 1
}

case "$os" in
  linux)
    mkdir -p "$work/stage/$name"
    install -m 755 "$binary" "$work/stage/$name/romodoro"
    install -m 644 "$root/packaging/linux/romodoro.desktop" "$root/packaging/icons/romodoro.png" "$root/LICENSE" "$work/stage/$name/"
    entry=$name
    executable="$name/romodoro"
    install -D -m 755 "$binary" "$work/usr/bin/romodoro"
    install -D -m 644 "$root/packaging/linux/romodoro.desktop" "$work/usr/share/applications/romodoro.desktop"
    install -D -m 644 "$root/packaging/icons/romodoro.png" "$work/usr/share/icons/hicolor/512x512/apps/romodoro.png"
    install -D -m 644 "$root/LICENSE" "$work/usr/share/licenses/romodoro/LICENSE"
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
  build_dmg
  packages=("$name.tar.gz" "$name.dmg")
else
  build_deb
  build_rpm
  packages=("$name.tar.gz" "$name.deb" "$name.rpm")
fi

cd "$out"
for package in "${packages[@]}"; do
  shasum -a 256 "$package" > "$package.sha256"
  echo "PASS $package: $(($(wc -c < "$package"))) bytes"
done
