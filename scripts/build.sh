#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

bindgen_version=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' Cargo.toml)
if ! .tools/bin/wasm-bindgen --version 2>/dev/null | grep -qF " $bindgen_version"; then
  cargo install wasm-bindgen-cli --version "$bindgen_version" --locked --root .tools
fi

cargo build --release --locked --target wasm32-unknown-unknown --target-dir target/wasm

rm -rf dist
cp -R web dist
.tools/bin/wasm-bindgen --target web --no-typescript --out-dir dist \
  target/wasm/wasm32-unknown-unknown/release/monstermalspiel.wasm

files=$(cd dist && find . -type f ! -name sw.js | LC_ALL=C sort)
version=$(cd dist && cat $files | git hash-object --stdin)
file_list=$(printf '"%s",' ./ $files)
sed "s|__VERSION__|$version|; s|__FILES__|[$file_list]|" web/sw.js > dist/sw.js
