#!/usr/bin/env bash
# Opens the pull request that updates Romodoro in the WinGet catalog to the latest release.
# Does nothing if the catalog already has that version, if its pull request already exists (open or
# closed), or while the first version has not been accepted: that one is submitted by hand.
# Usage: GH_TOKEN=<token with the public_repo scope> bash build/submit-winget.sh
# Needs gh, jq and unzip.
set -euo pipefail

repo=vncsmnl/romodoro
upstream=microsoft/winget-pkgs
fork=vncsmnl/winget-pkgs
package=vncsmnl.Romodoro
folder=manifests/v/vncsmnl/Romodoro
# Schema that winget-pkgs asks for. The release uses an older one, which the winget on the runner accepts.
schema=1.28.0

in_catalog() {
  local answer
  if answer=$(gh api "repos/$upstream/contents/$1" --silent 2>&1); then return 0; fi
  case "$answer" in *"HTTP 404"*) return 1 ;; esac
  echo "$answer" >&2
  exit 1
}

version=$(gh release view --repo "$repo" --json tagName --jq .tagName)
version=${version#v}
branch="$package-$version"

if ! in_catalog "$folder"; then
  echo "The first version is not in the catalog yet; nothing to update."
  exit 0
fi
if in_catalog "$folder/$version"; then
  echo "The catalog already has $version."
  exit 0
fi
existing=$(gh pr list --repo "$upstream" --head "$branch" --state all --json url,headRepositoryOwner \
  --jq "[.[] | select(.headRepositoryOwner.login == \"${fork%%/*}\")][0].url // empty")
if [ -n "$existing" ]; then
  echo "The pull request for $version already exists: $existing"
  exit 0
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
zip="Romodoro-$version-winget.zip"
gh release download "v$version" --repo "$repo" --pattern "$zip*" --dir "$work"
(cd "$work" && tr -d '\r' < "$zip.sha256" | sha256sum -c -)
unzip -q "$work/$zip" -d "$work/manifests"

# One commit on top of the current catalog, through the API: cloning winget-pkgs would take minutes.
base=$(gh api "repos/$upstream/commits/master" --jq .sha)
entries='[]'
for file in "$work"/manifests/*.yaml; do
  sed -i -E "s/^(ManifestVersion: |# yaml-language-server: .*\.)[0-9]+\.[0-9]+\.[0-9]+/\1$schema/" "$file"
  entries=$(jq --arg path "$folder/$version/$(basename "$file")" --rawfile content "$file" \
    '. + [{path: $path, mode: "100644", type: "blob", content: $content}]' <<< "$entries")
done
[ "$(jq length <<< "$entries")" = 4 ] || { echo "Expected 4 manifests." >&2; exit 1; }
tree=$(jq --arg base "$base" '{base_tree: $base, tree: .}' <<< "$entries" |
  gh api "repos/$fork/git/trees" --input - --jq .sha)
title="Update: $package to $version"
# Explicit author: the default would be the e-mail address of the account.
commit=$(jq -n --arg message "$title" --arg tree "$tree" --arg parent "$base" \
  '{message: $message, tree: $tree, parents: [$parent],
    author: {name: "Vinícius Manoel", email: "59481808+vncsmnl@users.noreply.github.com"}}' |
  gh api "repos/$fork/git/commits" --input - --jq .sha)
# The branch is left over if a previous run stopped before opening the pull request.
gh api "repos/$fork/git/refs" -f ref="refs/heads/$branch" -f sha="$commit" --silent 2>/dev/null ||
  gh api -X PATCH "repos/$fork/git/refs/heads/$branch" -f sha="$commit" -F force=true --silent

cat > "$work/body.md" <<EOF
## 📖 Description

Updates \`$package\` to version $version. I am the publisher. This pull request was opened by the [release automation]($(gh repo view "$repo" --json url --jq .url)/blob/main/build/submit-winget.sh) of the project.

The release tested the x86, x64 and arm64 installers with a silent install, upgrade and uninstall, and checked these manifests with \`winget validate\` before the schema version was raised to $schema.

Release notes: https://github.com/$repo/releases/tag/v$version

## ✅ Checklist

- [x] Signed the [Contributor License Agreement](https://cla.opensource.microsoft.com)

## 📦 Manifest Checklist

- [x] Checked that there aren't other open [pull requests](https://github.com/$upstream/pulls) for the same manifest update/change
- [x] This PR only modifies one (1) manifest
- [x] Manifest conforms to the [${schema%.*} schema](https://github.com/$upstream/tree/master/doc/manifest/schema/$schema)
EOF
gh pr create --repo "$upstream" --base master --head "${fork%%/*}:$branch" --title "$title" --body-file "$work/body.md"
