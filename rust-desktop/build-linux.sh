#!/usr/bin/env bash
# Vistara Muralis — build de release no Linux.
set -euo pipefail
cd "$(dirname "$0")"

echo "== Vistara Muralis: verificando dependências do sistema (eframe/winit) =="
if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install -y pkg-config libxcb1-dev libxkbcommon-dev libx11-dev \
    libxdo-dev libgtk-3-dev libwayland-dev libegl1-mesa-dev libgl1-mesa-dev
else
  echo "Gerenciador apt não encontrado; instale manualmente:"
  echo "  pkg-config, libxcb, libxkbcommon, libx11, libwayland, libegl, libgl"
fi

echo "== cargo build --release =="
cargo build --release
echo
echo "Pronto: ./target/release/vistara-muralis"
