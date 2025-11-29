#!/usr/bin/env bash

set -eu

if [ $# -lt 1 ]; then
    echo "Usage: $0 <install_dir>"
    exit 1
fi

INSTALL_DIR="$(readlink -f "$1")"

echo "Installing all workspace binaries into: $INSTALL_DIR/bin"
echo

CRATES=$(cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[].manifest_path' \
    | sed -e "s|$PWD/||" -e 's|Cargo.toml||' )

for crate in $CRATES; do
    echo "==> Installing $crate ..."
    cargo install --path "$crate" --root "$INSTALL_DIR"
done

echo
echo "All binaries installed into: $INSTALL_DIR/bin"