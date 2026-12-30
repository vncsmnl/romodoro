#!/usr/bin/env bash
# Installs the .deb and .rpm in clean containers, opens the app, checks the window and uninstalls.
# Usage: bash installer/tests/verify-linux-packages.sh <package folder> <x64|arm64> <version>
# DEB_IMAGES and RPM_IMAGES change the distributions. Needs Docker, on the architecture of the package.
set -euo pipefail

dist=$(cd "$1" && { pwd -W 2>/dev/null || pwd; })
name="Romodoro-linux-$2"
version=$3
read -ra deb_images <<< "${DEB_IMAGES:-ubuntu:22.04 debian:12}"
read -ra rpm_images <<< "${RPM_IMAGES:-fedora:43 opensuse/leap:16.0}"
images=("${deb_images[@]}" "${rpm_images[@]}")
# On Git Bash, prevents /path from becoming C:/path in the Docker arguments.
export MSYS_NO_PATHCONV=1

display="romodoro-display-$$"
logs=$(mktemp -d)
trap 'docker rm -f -v "$display" >/dev/null 2>&1 || true; rm -rf "$logs"' EXIT

# The X server runs in another container: installed next to the app, it would bring
# the X11 libraries and hide a dependency missing from the package.
# Each distribution has its own screen, and its window list goes to windows-<screen>.
docker run -d --name "$display" --ipc=shareable -v /tmp/.X11-unix ubuntu:24.04 bash -c '
  apt-get update -qq && apt-get install -y -qq --no-install-recommends xvfb x11-utils >/dev/null || exit 1
  for screen in $(seq "$0"); do Xvfb ":$screen" -ac -screen 0 1280x800x24 & done
  while sleep 1; do
    for screen in $(seq "$0"); do
      xwininfo -display ":$screen" -root -tree > "/tmp/.X11-unix/windows-$screen" 2>/dev/null
    done
  done' "${#images[@]}" >/dev/null

# Without the recommended packages: the app must open with only the required dependencies.
# shellcheck disable=SC2016 # The container's sh expands the variables.
check='
set -eu
fail() { echo "$1" >&2; exit 1; }
package=/packages/$1
case "$package" in
  *.deb)
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends "$package" >/dev/null
    installed=$(dpkg-query -W -f "\${Version}" romodoro)
    remove="apt-get remove -y -qq romodoro" ;;
  *)
    if command -v dnf >/dev/null; then
      dnf install -y -q --setopt=install_weak_deps=False "$package" >/dev/null
      remove="dnf remove -y -q romodoro"
    else
      zypper -n -q install --no-recommends --allow-unsigned-rpm "$package" >/dev/null
      remove="zypper -n -q remove romodoro"
    fi
    installed=$(rpm -q --qf "%{VERSION}" romodoro) ;;
esac
[ "$installed" = "$2" ] || fail "installed version: $installed"
files="/usr/bin/romodoro /usr/share/applications/romodoro.desktop /usr/share/icons/hicolor/512x512/apps/romodoro.png"
for file in $files; do [ -f "$file" ] || fail "missing $file"; done

x=/tmp/.X11-unix
tries=0
until [ -S "$x/X${DISPLAY#:}" ]; do
  tries=$((tries + 1)); [ $tries -lt 120 ] || fail "Xvfb did not start"; sleep 1
done
romodoro & app=$!
tries=0
until grep -q "\"Romodoro\"" "$x/windows-${DISPLAY#:}" 2>/dev/null; do
  kill -0 $app 2>/dev/null || fail "the app closed on its own"
  tries=$((tries + 1)); [ $tries -lt 30 ] || fail "no Romodoro window"; sleep 1
done
sleep 3
kill $app 2>/dev/null || fail "the app closed after opening the window"

$remove >/dev/null
for file in $files; do [ ! -e "$file" ] || fail "left behind: $file"; done
'

pids=()
for i in "${!images[@]}"; do
  package="$name.rpm"
  if [ "$i" -lt "${#deb_images[@]}" ]; then package="$name.deb"; fi
  docker run --rm --ipc="container:$display" --volumes-from "$display" -v "$dist:/packages:ro" \
    -e DISPLAY=":$((i + 1))" "${images[$i]}" sh -c "$check" sh "$package" "$version" > "$logs/$i" 2>&1 &
  pids+=($!)
done

failed=0
for i in "${!images[@]}"; do
  if wait "${pids[$i]}"; then
    echo "PASS ${images[$i]}: installs, opens the window and uninstalls"
  else
    failed=1
    echo "FAIL ${images[$i]}" >&2
    tail -n 20 "$logs/$i" >&2
  fi
done
exit $failed
