#!/bin/sh
# Builds Usagi's own browser runtime, which the web editor plays games in, from the same pinned
# source as the core, and puts it in web/public/usagi. Needs rustup's wasm32-unknown-emscripten
# target, cmake, and emscripten 5.0.6 (the version Usagi is verified with) on PATH:
#
#   rustup target add wasm32-unknown-emscripten
#   nix shell github:NixOS/nixpkgs/nixos-26.05#emscripten nixpkgs#cmake -c cores/usagi/web.sh
#
# cargo reports a failure for the crate's library, which cannot be a wasm shared object; the
# program, which is all this wants, is built before that.
set -e
root=$(cd "$(dirname "$0")/../.." && pwd)
src=${USAGI_SRC:-$root/target/usagi/src}
toolchain=$(dirname "$(readlink -f "$(command -v emcc)")")/../share/emscripten/cmake/Modules/Platform/Emscripten.cmake
# A cache made by another emscripten version fails at the link with missing headers, so the
# cache is kept per version.
export EM_CACHE=${EM_CACHE:-$HOME/.cache/emscripten-slot-506}
mkdir -p "$EM_CACHE"
cd "$src"
CMAKE_TOOLCHAIN_FILE=$toolchain \
EMCC_CFLAGS="-fwasm-exceptions -sSUPPORT_LONGJMP=wasm -s USE_LIBPNG=1 -s USE_OGG=1 -s USE_VORBIS=1" \
  cargo build --release --target wasm32-unknown-emscripten --bin usagi
out=target/wasm32-unknown-emscripten/release
mkdir -p "$root/web/public/usagi"
cp "$out/usagi.js" "$out/usagi.wasm" "$root/web/public/usagi/"
# The page a game exported for the web plays in, which the standalone build's Export uses.
cp web/shell.html "$root/web/public/usagi/shell.html"
echo "built web/public/usagi/usagi.js and usagi.wasm"
