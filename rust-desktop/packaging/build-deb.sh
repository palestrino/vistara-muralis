#!/usr/bin/env bash
# Wallora — gera o .deb (Debian/Ubuntu) com cargo-deb.
# Saída: target/debian/wallora_1.0.0_amd64.deb
# Instalar: sudo apt install ./target/debian/wallora_1.0.0_amd64.deb
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo-deb >/dev/null 2>&1; then
  echo "== instalando cargo-deb =="
  cargo install cargo-deb
fi

cargo deb
echo
echo "Pronto: target/debian/wallora_1.0.0_amd64.deb"
echo "Instalar: sudo apt install ./target/debian/wallora_1.0.0_amd64.deb"
