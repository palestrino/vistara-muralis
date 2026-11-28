#!/usr/bin/env bash
# Vistara Muralis — gera o Flatpak (.flatpak) com flatpak-builder.
# Empacota o binário já compilado (target/release/vistara-muralis).
# Saída: vistara-muralis.flatpak (na pasta rust-desktop/)
# Instalar: flatpak --user install vistara-muralis.flatpak
# Rodar: flatpak run io.github.palestrino.VistaraMuralis
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release

# O runtime do Flatpak (org.freedesktop.Platform 24.08) não traz as
# bibliotecas do menu da bandeja: libxdo (muda) e libayatana-appindicator
# com suas dependências. Sem elas o app nem abre:
# "error while loading shared libraries: libxdo.so.3".
# O script copia os .so do sistema para packaging/flatpak-libs/ e o
# manifesto os instala em /app/lib. (Para o Flathub, o certo seria
# compilar essas libs do código-fonte como módulos do manifesto.)
copy_lib() {
  local soname="$1" pkg="$2" path
  path=$(ldconfig -p | awk -v s="$soname" '$1==s {print $NF; exit}')
  if [ -z "$path" ]; then
    echo "ERRO: $soname não encontrado. Instale: sudo apt install -y $pkg" >&2
    exit 1
  fi
  mkdir -p packaging/flatpak-libs
  cp -L "$path" "packaging/flatpak-libs/$soname"
  echo "  $soname <- $path"
}
echo "== Copiando bibliotecas da bandeja para o Flatpak =="
copy_lib libxdo.so.3 libxdo3
copy_lib libayatana-indicator3.so.7 libayatana-indicator3-7
copy_lib libdbusmenu-glib.so.4 libdbusmenu-glib4
copy_lib libdbusmenu-gtk3.so.4 libdbusmenu-gtk3-4
copy_lib libayatana-appindicator3.so.1 libayatana-appindicator3-1

sudo apt-get install -y flatpak flatpak-builder
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user install -y flathub org.freedesktop.Platform//24.08 org.freedesktop.Sdk//24.08

flatpak-builder --force-clean --repo=repo build-dir packaging/io.github.palestrino.VistaraMuralis.yaml
flatpak build-bundle repo vistara-muralis.flatpak io.github.palestrino.VistaraMuralis
echo
echo "Pronto: vistara-muralis.flatpak"
echo "Instalar: flatpak --user install vistara-muralis.flatpak"
echo "Rodar: flatpak run io.github.palestrino.VistaraMuralis"
