#!/usr/bin/env bash
# Wallora — gera o Flatpak (.flatpak) com flatpak-builder.
# Empacota o binário já compilado (target/release/wallora).
# Saída: wallora.flatpak (na pasta rust-desktop/)
# Instalar: flatpak --user install wallora.flatpak
# Rodar: flatpak run io.github.palestrino.Wallora
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release

sudo apt-get install -y flatpak flatpak-builder
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user install -y flathub org.freedesktop.Platform//24.08 org.freedesktop.Sdk//24.08

flatpak-builder --force-clean --repo=repo build-dir packaging/io.github.palestrino.Wallora.yaml
flatpak build-bundle repo wallora.flatpak io.github.palestrino.Wallora
echo
echo "Pronto: wallora.flatpak"
echo "Instalar: flatpak --user install wallora.flatpak"
echo "Rodar: flatpak run io.github.palestrino.Wallora"
