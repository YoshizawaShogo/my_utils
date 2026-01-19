#!/bin/bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <install_dir>" >&2
  exit 1
fi

INSTALL_DIR="$(readlink -f "$1")"
ROOT_DIR="$(pwd -P)"

echo "Installing workspace binaries into: $INSTALL_DIR/bin"
echo

# binary packageだけ抽出（targets に kind=["bin"] があるもの）
mapfile -t PKGS < <(
  cargo metadata --no-deps --format-version 1 \
  | jq -r '
      .packages[]
      | select(any(.targets[]; (.kind|index("bin"))))
      | .manifest_path
    ' \
  | sed -e "s|^$ROOT_DIR/||" -e 's|/Cargo.toml$||'
)

if [[ ${#PKGS[@]} -eq 0 ]]; then
  echo "error: no binary packages found in workspace" >&2
  exit 2
fi

for crate in "${PKGS[@]}"; do
  echo "==> Installing $crate ..."
  cargo install --locked --path "$crate" --root "$INSTALL_DIR"
done

echo
echo "All binaries installed into: $INSTALL_DIR/bin"
