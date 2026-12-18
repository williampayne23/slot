#!/bin/sh
# Fetches Usagi's own ready-made runtimes, which the standalone Make page attaches a game to when
# it exports one for Windows, macOS or Linux, and puts each program in web/public/runtimes.
# They come from Usagi's releases, each checked against the checksum published beside it.
#
#   cores/usagi/runtimes.sh [version]
#
# These are upstream's builds, not this repository's patched engine. A game made here runs on
# them as long as it keeps to what that version of Usagi has.
set -e
version=${1:-1.3.3}
base=${USAGI_RELEASES:-https://github.com/brettchalupa/usagi/releases/download}
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$root/web/public/runtimes
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch() { # target, archive name, program inside it
	archive=usagi-$version-$2
	echo "fetching $archive"
	curl -fsSL -o "$work/$archive" "$base/v$version/$archive"
	curl -fsSL -o "$work/$archive.sha256" "$base/v$version/$archive.sha256"
	want=$(cut -d' ' -f1 "$work/$archive.sha256")
	got=$(shasum -a 256 "$work/$archive" | cut -d' ' -f1)
	[ "$want" = "$got" ] || { echo "$archive does not match its checksum" >&2; exit 1; }
	mkdir -p "$work/$1" "$out/$1"
	case $archive in
	*.zip) unzip -q -o "$work/$archive" -d "$work/$1" ;;
	*) tar -xzf "$work/$archive" -C "$work/$1" ;;
	esac
	found=$(find "$work/$1" -type f -name "$3" | head -n 1)
	[ -n "$found" ] || { echo "no $3 in $archive" >&2; exit 1; }
	cp "$found" "$out/$1/$3"
}

fetch linux linux-x86_64.tar.gz usagi
fetch linux-aarch64 linux-aarch64.tar.gz usagi
fetch macos macos.tar.gz usagi
fetch windows windows-x86_64.zip usagi.exe
echo "$version" > "$out/version.txt"
echo "put Usagi $version runtimes in web/public/runtimes"
