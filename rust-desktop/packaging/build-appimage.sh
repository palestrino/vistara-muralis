#!/usr/bin/env bash
# Vistara Muralis — gera o AppImage com linuxdeploy + appimagetool.
# Saída: VistaraMuralis-x86_64.AppImage (na pasta rust-desktop/)
# Rodar: ./VistaraMuralis-x86_64.AppImage
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release

# AppImages precisam de FUSE para rodar (e para rodar o linuxdeploy/appimagetool).
if ! ldconfig -p 2>/dev/null | grep -q libfuse.so.2; then
  echo "== instalando libfuse2 (necessário para AppImages) =="
  sudo apt-get install -y libfuse2
fi

# ferramentas (baixadas uma vez, ficam na pasta rust-desktop/)
if [ ! -x linuxdeploy-x86_64.AppImage ]; then
  echo "== baixando linuxdeploy =="
  wget -q https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
  chmod +x linuxdeploy-x86_64.AppImage
fi
if [ ! -x appimagetool-x86_64.AppImage ]; then
  echo "== baixando appimagetool =="
  wget -q https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x appimagetool-x86_64.AppImage
fi
# o linuxdeploy procura o appimagetool pelo nome no PATH
ln -sf appimagetool-x86_64.AppImage appimagetool
export PATH="$PWD:$PATH"

./linuxdeploy-x86_64.AppImage --appdir AppDir \
  --executable target/release/vistara-muralis \
  --desktop-file assets/vistara-muralis.desktop \
  --icon-file assets/vistara-muralis-icon.png \
  --output appimage
echo
echo "Pronto: VistaraMuralis-x86_64.AppImage"
echo "Rodar: ./VistaraMuralis-x86_64.AppImage"
echo "(sem FUSE, dá para extrair e rodar: ./VistaraMuralis-x86_64.AppImage --appimage-extract && ./squashfs-root/AppRun)"
