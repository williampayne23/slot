#!/bin/sh
set -eu

device_cflags="-mcpu=cortex-a53"
repo="https://github.com/jtothebell/fake-08"
# The pinned commit saves no Lua state. This is the source half of jtothebell/fake-08#288.
patch="$(cd "$(dirname "$0")" && pwd)/save-states.patch"

usage() {
	echo "usage: $0 stamp COMMIT | build COMMIT WORKDIR OUT" >&2
	exit 2
}

stamp() {
	echo "commit=$1"
	echo "source=$repo (recursive clone, for the z8lua submodule)"
	echo "recipe=make -C platform/libretro platform=unix"
	echo "device_cflags=$device_cflags"
	echo "patch=save-states.patch $(cksum <"$patch")"
}

build() {
	commit="$1" work="$2" out="$3"
	src="$work/src"

	rm -rf "$work"
	mkdir -p "$work"
	git clone --quiet "$repo" "$src"
	git -C "$src" checkout --quiet "$commit"
	git -C "$src" submodule update --quiet --init --recursive
	git -C "$src" apply "$patch"

	CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" make -C "$src/platform/libretro" platform=unix \
		-j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$src/platform/libretro/fake08_libretro.so" "$out"
	cp "$src/LICENSE.MD" "$out.license"
	stamp "$commit" >"$out.meta"
}

case "${1:-}" in
stamp) [ $# -eq 2 ] || usage; stamp "$2" ;;
build) [ $# -eq 4 ] || usage; build "$2" "$3" "$4" ;;
*) usage ;;
esac
