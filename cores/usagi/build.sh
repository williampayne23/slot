#!/bin/sh
set -eu

device_cflags="-mcpu=cortex-a53"
# raylib mixes sound on a device with no output (miniaudio's null backend) at a
# fixed rate, and the core hands the mix to the frontend instead.
audio_cflags="-DMA_ENABLE_ONLY_SPECIFIC_BACKENDS -DMA_ENABLE_NULL -DAUDIO_DEVICE_SAMPLE_RATE=48000"
repo="https://codeberg.org/brettchalupa/usagi"
# Usagi is a program with a window. The patch adds a libretro core to it: software
# rendered, no window, the frontend pacing frames, feeding buttons and taking the picture.
patch="$(cd "$(dirname "$0")" && pwd)/slot-core.patch"
cmake_version="3.31.6"

usage() {
	echo "usage: $0 stamp COMMIT | build COMMIT WORKDIR OUT" >&2
	exit 2
}

stamp() {
	echo "commit=$1"
	echo "source=$repo"
	echo "recipe=cargo build --release --features libretro --lib"
	echo "audio_cflags=$audio_cflags"
	echo "device_cflags=$device_cflags"
	echo "patch=slot-core.patch $(cksum <"$patch")"
}

# raylib's build wants cmake and bindgen wants libclang. The box's own cmake package
# has been missing from its mirror, so cmake comes from its release instead.
tools() {
	if ! command -v clang >/dev/null 2>&1; then
		apt-get -o Acquire::Retries=5 update >/dev/null
		DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
			libclang-dev clang >/dev/null
	fi
	if ! command -v cmake >/dev/null 2>&1; then
		dir="cmake-$cmake_version-linux-$(uname -m)"
		curl -fsSL "https://github.com/Kitware/CMake/releases/download/v$cmake_version/$dir.tar.gz" | tar xz -C /opt
		PATH="/opt/$dir/bin:$PATH"
		export PATH
	fi
}

build() {
	commit="$1" work="$2" out="$3"
	src="$work/src"

	rm -rf "$src"
	mkdir -p "$work"
	git clone --quiet "$repo" "$src"
	git -C "$src" checkout --quiet "$commit"
	git -C "$src" apply "$patch"

	tools
	(cd "$src" && CFLAGS="$device_cflags $audio_cflags" cargo build --release --features libretro --lib \
		--target-dir "../target")

	mkdir -p "$(dirname "$out")"
	cp "$work/target/release/libusagi_libretro.so" "$out"
	cp "$src/UNLICENSE" "$out.license"
	stamp "$commit" >"$out.meta"
}

case "${1:-}" in
stamp) [ $# -eq 2 ] || usage; stamp "$2" ;;
build) [ $# -eq 4 ] || usage; build "$2" "$3" "$4" ;;
*) usage ;;
esac
