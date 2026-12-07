#!/usr/bin/env bash
# Build the device tree as a given version and publish it as a release on this fork.
# The release carries slot-v<version>-h700.zip and the versions.json that the on-device
# "Check for Updates" reads from .../releases/latest/download/versions.json.
set -euo pipefail

REPO="${SLOT_REPO:-williampayne23/slot}"
BASEOS_REPO="${BASEOS_REPO:-pvaibhav/BaseOS}"

version="${1:-}"
if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "usage: $0 MAJOR.MINOR.PATCH   (eg 2.0.1)" >&2
  exit 2
fi
tag="fork-v$version"
out="slot-v$version"
zip="$out-h700.zip"
work="target-device/release"

if [ -n "$(git status --porcelain)" ]; then
  echo "commit your changes first: the release is tagged at HEAD" >&2
  exit 1
fi
head="$(git rev-parse HEAD)"
if [ -z "$(git branch -r --contains "$head" | grep '^ *origin/' || true)" ]; then
  echo "push HEAD to origin first: GitHub has to know the commit the release is tagged at" >&2
  exit 1
fi
if gh release view "$tag" --repo "$REPO" > /dev/null 2>&1; then
  echo "$tag is already released" >&2
  exit 1
fi

rm -rf "$work"
mkdir -p "$work"
SLOT_VERSION="$version" task dist:device OUT="$work/$out"
strings "$work/$out/System/slot" | grep -c "$version" > /dev/null ||
  echo "warning: could not find $version in the built binary" >&2

(cd "$work" && zip -qry "$zip" "$out")
size="$(wc -c < "$work/$zip" | tr -d ' ')"
sha="$(shasum -a 256 "$work/$zip" | cut -d' ' -f1)"
slot="$(jq -n --arg v "$version" --arg t "$tag" --arg z "$zip" --argjson s "$size" --arg h "$sha" \
  '{version: $v, tag: $t, zip: $z, size: $s, sha256: $h}')"

baseos="$(gh release view --repo "$BASEOS_REPO" --json tagName,isPrerelease,assets | jq '
  select(.isPrerelease == false)
  | .tagName as $t | ($t | ltrimstr("v")) as $v
  | select($v | test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))
  | [.assets[] | select(.name | test("^baseos-[a-z0-9]+-.*\\.bosupd$"))
     | select((.digest // "") | test("^sha256:[0-9a-f]{64}$"))] as $files
  | select(($files | length) > 0)
  | {version: $v, tag: $t, files: ($files | map({
      key: (.name | capture("^baseos-(?<t>[a-z0-9]+)-").t),
      value: {name: .name, size: .size, sha256: (.digest | ltrimstr("sha256:"))}
    }) | from_entries)}' 2> /dev/null || true)"
[ -n "$baseos" ] || baseos=null

jq -n --argjson slot "$slot" --argjson baseos "$baseos" \
  '{stable: $slot, current: $slot} + (if $baseos == null then {} else {baseos: $baseos} end)' \
  > "$work/versions.json"

gh release create "$tag" "$work/$zip" "$work/versions.json" --repo "$REPO" --target "$head" \
  --title "slot $version" --notes "Fork build $version. Installed from the device with Check for Updates."
echo "released $tag: devices will be offered $version"
