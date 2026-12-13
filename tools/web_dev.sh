#!/bin/sh
# Gamebit's web page with hot reload and no slot running: its server alone over a card
# folder, and Vite in front of it. usage: tools/web_dev.sh [root]   (default ./sdcard)
set -e
cd "$(dirname "$0")/.."
root=${1:-./sdcard}
cargo build -p slot --example serve
target/debug/examples/serve "$root" 2003 1234 &
server=$!
trap 'kill $server 2>/dev/null' EXIT
trap 'exit 130' INT TERM
cd web
bun install --frozen-lockfile
SLOT_URL=http://localhost:2003 bun run dev -- --open "/?pin=1234&redirect=/make"
