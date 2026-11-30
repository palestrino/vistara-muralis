# Vistara Muralis — Desktop (Rust)

Aplicativo desktop para **Windows e Linux** que permite baixar e aplicar
wallpapers em alta qualidade, com tema dark OLED.

- **UI em pt-BR**, fundo `#0B0B0F` (OLED puro `#000000` opcional), superfícies/cards `#16161C`, acento `#7C5CFF`, secundário ciano `#22D3EE`.
- **Fontes:** só **Wallhaven** (sem chave), **Bing do dia** (sem chave) e **NASA APOD** (funciona com a DEMO_KEY gratuita, chave própria recomendada — campo nas Configurações; o app nunca inventa chave).
- **Papel de parede automático:** troca diária com o Bing do dia e/ou a
  NASA APOD — ligue em Configurações → "🗓 Papel de parede automático".
  Verifica na abertura do app e a cada 60 minutos com o app aberto; a
  última troca (data, fonte e título) aparece na mesma seção.
- **Rodar em 2º plano:** ícone na bandeja do sistema (Windows e Linux),
  fechar minimiza para a bandeja em vez de encerrar, e opção de iniciar
  com o sistema — Configurações → "🖥 Rodar em 2º plano".
- **Busca por texto** na fonte ativa ou em "Todas as fontes".
- **Navegação por estilos:** Todos, Natureza, Cidade, Abstrato, Espaço,
  Minimalista, Anime, Animais, Carros, Praia e Mar, Montanhas, AMOLED,
  Flores, Arquitetura, Tecnologia — cada estilo mapeia para query/tags por fonte.
- **Navegação lateral:** Início (grade + busca), Explorar (fontes e coleções prontas), Favoritos, Coleções, Downloads e Configurações. Os estilos em pílulas (Natureza, Espaço, Anime…) só aparecem quando a fonte é o Wallhaven ou todas as fontes — o Bing e a NASA são "foto do dia" e não têm busca por estilo. O detalhe mostra autor, tags, resolução e relacionados, com atalhos **F** favoritar, **D** baixar, setas navegar e **Esc** fechar; aplicar abre um painel com monitor, ajuste (preencher/ajustar/centralizar/estender), prévia e confirmação.
- **Qualidade máxima permitida pelo dispositivo:** o app detecta a resolução
  do monitor principal e escolhe a maior variante de URL disponível que cubra
  essa resolução (Wallhaven: arquivo original; Bing: UHD quando existe;
  NASA: URL original). A resolução aparece no card.
- **Download** em `~/Pictures/Vistara Muralis` (Windows: `Pictures\Vistara Muralis`) antes de aplicar.
- **Aplicar papel de parede:** Windows via crate `wallpaper`
  (SystemParametersInfoW); Linux via crate `wallpaper` com fallback por DE
  (GNOME `gsettings picture-uri(-dark)`, KDE Plasma `qdbus`, XFCE
  `xfconf-query`, `feh --bg-fill`). O método usado aparece no log; se falhar,
  o erro mostra o comando manual.
- **Favoritos** persistidos em JSON (`~/.config/vistara-muralis/favorites.json`).
- **Configurações:** pasta de download, chave da NASA APOD (com instruções),
  OLED puro (`#000000`) vs fundo `#0B0B0F`, ajuste de aplicação.
- Miniaturas com carregamento assíncrono e cache em disco
  (`~/.cache/vistara-muralis/thumbs`).

## Compilar — Linux

Dependências do sistema (Ubuntu/Debian; o app em si não precisa de GTK):

```bash
sudo apt install -y build-essential pkg-config libssl-dev libgtk-3-dev \
  libxcb1-dev libxkbcommon-dev libx11-dev libxdo-dev \
  libwayland-dev libegl1-mesa-dev libgl1-mesa-dev \
  libayatana-appindicator3-dev
```

- `build-essential` e `pkg-config` — compilador C e o `pkg-config` dos
  build scripts.
- `libssl-dev` — OpenSSL, exigido pelo `reqwest` com `native-tls`.
- `libgtk-3-dev` — GTK3, exigido pelo menu da bandeja (`gtk`/`muda`) e
  pelo `libappindicator-sys`.
- `libxdo-dev` — exigido pelo menu da bandeja (`muda`, usado pelo
  `tray-icon`); sem ele o link falha com `unable to find library -lxdo`.
- O resto é janela/OpenGL do `eframe`. A última
  (`libayatana-appindicator3-dev`) é exigida pelo ícone da
  bandeja do sistema (`tray-icon`). Sem ela o build falha no
  `libappindicator-sys` (erro de pkg-config).

Depois:

```bash
./build-linux.sh
# ou manualmente:
cargo build --release
./target/release/vistara-muralis
```

## Compilar — Windows

Pré-requisito: Rust toolchain MSVC
([rustup.rs](https://rustup.rs) — instale o "Desktop development with C++"
do Visual Studio ou o Build Tools).

```powershell
.\build-windows.ps1
# ou manualmente:
cargo build --release --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\vistara-muralis.exe
```

Não há dependências extras no Windows: o binário usa a API nativa
(SystemParametersInfoW) para aplicar o papel de parede. O TLS usa o
Schannel nativo do Windows (reqwest com `native-tls`), sem `ring`/gcc.

## Empacotar em .msi (instalador do Windows)

Basta rodar o script — ele prepara tudo sozinho: instala o `cargo-wix`
(se faltar), garante o target MSVC do Rust e, se o WiX Toolset v3 não
estiver no PATH, baixa só os binários do WiX v3.14.1 (sem precisar de
administrador) e os coloca no PATH do usuário e no PATH da sessão.
Só o Rust precisa estar instalado antes (`https://rustup.rs/`).

```powershell
.\build-msi.ps1
# ou manualmente (precisa do WiX v3.14 e do cargo-wix já instalados):
cargo wix --target x86_64-pc-windows-msvc
```

Saída: `target\wix\vistara-muralis-1.0.0-x86_64.msi`. O instalador coloca o
app em `C:\Program Files\vistara-muralis\bin\vistara-muralis.exe`, cria atalhos no
Menu Iniciar e na Área de Trabalho, coloca a pasta `bin` no PATH do sistema
(para rodar `vistara-muralis` de qualquer terminal) e registra a desinstalação em
Configurações → Aplicativos (o MSI novo substitui o antigo: é só
instalar por cima para atualizar). As telas do instalador são em
inglês. A configuração do instalador vive em `wix\main.wxs` (gerado
com `cargo wix init` e ajustado com os atalhos; o `License.rtf` é a
licença MIT exibida na instalação).

## Empacotar para Linux (.deb, AppImage, Flatpak)

Os três usam o binário de `cargo build --release` e o lançador
`assets/vistara-muralis.desktop` + ícone `assets/vistara-muralis-icon.png`. Scripts em
`packaging/` (rode dentro de `rust-desktop/`).

### .deb (Debian/Ubuntu)

```bash
bash packaging/build-deb.sh
# instala o cargo-deb sozinho na primeira vez
sudo apt install ./target/debian/vistara-muralis_1.0.0_amd64.deb
```

Instala o binário em `/usr/bin/vistara-muralis`, o lançador em
`/usr/share/applications/vistara-muralis.desktop` e o ícone em
`/usr/share/icons/hicolor/256x256/apps/vistara-muralis.png`. A lista de
arquivos vive em `[package.metadata.deb]` no `Cargo.toml`.

### AppImage (qualquer distro)

```bash
bash packaging/build-appimage.sh
./VistaraMuralis-x86_64.AppImage
```

Baixa o `linuxdeploy` e o `appimagetool` na primeira vez e embute as
bibliotecas que o binário precisa. Precisa de FUSE para rodar
(`sudo apt install libfuse2` no Debian/Ubuntu); sem FUSE, dá para
extrair e rodar: `./VistaraMuralis-x86_64.AppImage --appimage-extract &&
./squashfs-root/AppRun`.

### Flatpak

```bash
bash packaging/build-flatpak.sh
flatpak --user install vistara-muralis.flatpak
flatpak run io.github.palestrino.VistaraMuralis
```

O manifesto é `packaging/io.github.palestrino.VistaraMuralis.yaml`
(runtime `org.freedesktop.Platform` 24.08). Ele empacota o binário
já compilado — o envio ao Flathub exigiria compilar do código-fonte
com as dependências vendadas, que é outro trabalho.

O runtime não traz as bibliotecas do menu da bandeja (`libxdo`,
`libayatana-appindicator` e dependências), e sem elas o app nem abre
(`error while loading shared libraries: libxdo.so.3`). O
`build-flatpak.sh` copia esses `.so` do sistema para
`packaging/flatpak-libs/` (não vão pro repo) e o manifesto os instala
em `/app/lib`. O manifesto também pede `--socket=session-bus`: a
bandeja (StatusNotifier), o xfconf do XFCE e o dconf do GNOME vivem
no barramento da sessão — sem ele, a bandeja não aparece e o
"Aplicar" não chega ao ambiente.

Limite honesto: o Flatpak não foi testado aqui (nem o .deb nem o
AppImage — não há `flatpak-builder`, `cargo-deb` nem `linuxdeploy`
nesta VM). Se ao rodar aparecer outro `error while loading shared
libraries`, anota o nome da lib que falta e avisa: o conserto é o
mesmo padrão (copiar o `.so` no `build-flatpak.sh` e instalar em
`/app/lib` no manifesto).

## Ícone e janela do terminal

- **Ícone**: o `.exe` carrega o ícone (quadrado violeta com "W"
  branco) embutido de `assets/vistara-muralis.ico` pelo `build.rs` (crate
  `winres`, só no Windows). A janela e a bandeja usam o mesmo desenho.
  O instalador `.msi` usa `wix\vistara-muralis.ico` para o ícone do produto e
  dos atalhos.
- **Sem terminal**: em `release` o app abre só a janela, sem a janela
  preta do terminal junto (`windows_subsystem = "windows"` no
  `main.rs`). Em `debug` o terminal continua aparecendo, para ver os
  logs. O modo `--daily-once` continua funcionando em `release`
  (o resultado fica registrado em `daily_state.json`).

## Erro "failed to find tool gcc.exe" / "error calling dlltool"

Esse erro significa que o `cargo` está compilando para o target **GNU**
(`x86_64-pc-windows-gnu`) em vez do **MSVC** — o log mostra
`CC_x86_64-pc-windows-gnu` e o `windows-sys` pedindo `dlltool.exe`.
O target GNU exige o MinGW (`gcc.exe` + `dlltool.exe`); o Vistara Muralis usa MSVC.

Correção (o `build-windows.ps1` já faz isso):

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
rustup default stable-x86_64-pc-windows-msvc
cd "C:\Users\<você>\Downloads\vistara-muralis-2026-11-16\rust-desktop"
rustup override set stable-x86_64-pc-windows-msvc
cargo clean
cargo build --release --target x86_64-pc-windows-msvc
```

Confirme antes com `rustc -vV`: a linha `host:` tem que ser
`x86_64-pc-windows-msvc`. Se o build passar a falhar com
`link.exe not found`, falta o Visual Studio Build Tools com a carga
"Desktop development with C++". Se preferir ficar no GNU, instale o
MinGW-w64 completo (MSYS2 + `mingw-w64-x86_64-toolchain`) e ponha
`C:\msys64\mingw64\bin` no PATH — mas o MSVC é o caminho recomendado.

## Papel de parede automático (Bing e NASA)

Em **Configurações → "🗓 Papel de parede automático"**:

- **Toggle ligar/desligar** — desligado por padrão.
- **Fonte do dia:** "Bing do dia", "NASA APOD" ou "Alternar Bing e NASA"
  (dia par do mês: Bing; dia ímpar: NASA APOD).
- **Chave da NASA:** o app vem com a `DEMO_KEY` (gratuita, limitada a
  30 requisições/hora). Para uso diário sem limite, crie a sua grátis em
  https://api.nasa.gov — é só um cadastro, sem cartão — e cole no campo.
- **Botão "Aplicar o de hoje agora":** aplica a imagem do dia na hora,
  mesmo que a troca de hoje já tenha acontecido.
- **Status:** mostra a última troca (data • fonte — título) ou "Nunca
  trocado", e o erro da última tentativa quando houver.

Como funciona por dentro:

- O estado fica em `~/.config/vistara-muralis/daily_state.json`
  (`last_date`, `last_source`, `last_title`, `last_url`, `last_error`).
- A imagem do dia é baixada para `Pictures/Vistara Muralis/daily/` e aplicada
  com o mesmo método do botão Aplicar.
- Se o APOD do dia for vídeo (a NASA publica vídeos alguns dias), o app
  tenta o APOD de ontem e, se também for vídeo, cai para o Bing do dia.
- Falhas nunca travam o app: ficam só no log/status e a troca é tentada
  de novo na próxima verificação (abertura ou a cada 60 minutos).

**Limite honesto: a troca só acontece enquanto o app está aberto.**
Não é um serviço do sistema. Para trocar com o app fechado, agende o
app com a flag `--daily-once` (aplica a troca do dia e sai, sem abrir
a janela):

Windows — Agendador de Tarefas (uma vez, como administrador):

```powershell
schtasks /create /tn "VistaraMuralisDiario" /tr "\"C:\Users\<você>\Downloads\vistara-muralis\rust-desktop\target\x86_64-pc-windows-msvc\release\vistara-muralis.exe\" --daily-once" /sc daily /st 08:00
```

Linux — systemd timer (arquivos em `~/.config/systemd/user/`):

```ini
# vistara-muralis-daily.service
[Service]
ExecStart=%h/vistara-muralis/rust-desktop/target/release/vistara-muralis --daily-once

# vistara-muralis-daily.timer
[Timer]
OnCalendar=daily
Persistent=true
[Install]
WantedBy=timers.target
```

```bash
systemctl --user enable --now vistara-muralis-daily.timer
```

## Rodar em 2º plano (bandeja do sistema)

Em **Configurações → "🖥 Rodar em 2º plano"**:

- **Ativar ícone na bandeja** (ligado por padrão): mostra o ícone do
  Vistara Muralis (quadrado violeta com "W" branco, desenhado em código, sem
  arquivo externo) na bandeja do sistema, com o menu:
  - **Abrir o Vistara Muralis** — mostra/restaura a janela (o clique no ícone
    faz o mesmo).
  - **Aplicar o de hoje (Bing/NASA)** — aplica a imagem do dia na hora.
  - **Sair** — encerra o app de verdade.
- **Fechar minimiza para a bandeja** (ligado por padrão): o ✕ da janela
  esconde o app na bandeja em vez de encerrar. A troca diária continua
  rodando (verificação a cada 60 minutos) com a janela fechada.
  Para sair de verdade, use "Sair" no menu da bandeja.
- **Iniciar com o sistema** (desligado por padrão): o app abre já
  minimizado na bandeja ao ligar o computador.
  - Windows: cria a entrada `Vistara Muralis` em
    `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` apontando para
    o exe atual com `--minimized` (via `reg.exe`, sem nova dependência).
  - Linux: cria `~/.config/autostart/vistara-muralis.desktop`
    (`Exec="<exe>" --minimized`).
  - Desligar remove a entrada/arquivo. O status aparece na seção.
- **Botão "Minimizar para a bandeja agora":** testa o comportamento sem
  fechar a janela.

Outras formas de abrir minimizado / sem janela:

```powershell
# Windows — abrir já na bandeja:
.\target\x86_64-pc-windows-msvc\release\vistara-muralis.exe --minimized
```

```bash
# Linux — abrir já na bandeja:
./target/release/vistara-muralis --minimized
```

**Limites honestos:**

- No Linux a bandeja depende do ambiente suportar StatusNotifier /
  AppIndicator: KDE Plasma e a maioria dos ambientes sim; no GNOME puro
  pode ser preciso instalar a extensão **AppIndicator** (GNOME Extensions)
  para o ícone aparecer.
- Se o ambiente não suportar bandeja, o app avisa em Configurações e
  continua funcionando normalmente, só sem o ícone — e se for aberto com
  `--minimized` sem bandeja disponível, a janela é mostrada mesmo assim
  (para o app não ficar invisível sem como reabrir).
- O ícone é desenhado em código (RGBA gerado no próprio Rust); não há
  arquivo de imagem externo para se perder.
- Se uma miniatura falhar (download ou decodificação), o card mostra
  "Prévia indisponível" com um botão de retry, em vez de ficar em
  "Carregando…" para sempre; uma nova busca também tenta de novo.
- A NASA APOD às vezes devolve um placeholder (o logo da NASA) no lugar
  da foto do dia: esses itens são descartados e duplicatas são removidas.
  Se só houver placeholders, a busca da NASA avisa em vez de mostrar 7
  cards iguais do logo.

## Como aplicar um wallpaper

1. Abra o app, busque por texto ou escolha um estilo (ex.: AMOLED).
2. Clique num wallpaper para ver a prévia em alta, a resolução e a fonte.
3. Clique em **Aplicar** (baixa em alta qualidade para `Pictures/Vistara Muralis`
   e aplica como papel de parede) ou **Baixar** (só salva o arquivo).
4. O método usado aparece na barra de status e no log (aba Configurações).
   Se falhar, o erro traz o comando manual — ex. no GNOME:
   `gsettings set org.gnome.desktop.background picture-uri "file:///home/<você>/Pictures/Vistara Muralis/vistara-muralis-....jpg"`.

## Fontes e limites honestos

- **Wallhaven:** API pública, sem chave, só conteúdo SFW (`purity=100`).
- **Bing do dia:** API pública, sem chave
  (`bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR`).
  A variante UHD (3840x2160) é usada quando existe (confirmada com HEAD);
  senão usa a 1920x1080.
- **NASA APOD:** `api.nasa.gov/planetary/apod` com a chave configurada
  (padrão `DEMO_KEY`, limitada). Só entram dias com `media_type == "image"`;
  dias de vídeo são descartados — na troca diária, tenta o dia anterior
  e depois cai para o Bing.

## Estrutura

```
Cargo.toml
src/
  main.rs       — app eframe/egui: sidebar, busca, grade, detalhe, aplicar
  theme.rs      — sistema visual OLED: paleta, tipografia, cards, selos, toggle
  models.rs     — WallpaperItem, SourceKind, DailySource, Style, Settings
  sources.rs    — clientes Wallhaven / Bing / NASA APOD
  daily.rs      — troca automática diária (Bing/NASA), estado em daily_state.json, --daily-once
  tray.rs       — ícone da bandeja (menu Abrir / Hoje / Sair) + autostart (Run no Windows, .desktop no Linux)
  quality.rs    — resolução do monitor + escolha da maior variante
  apply.rs      — aplicar wallpaper (Windows + fallbacks Linux por DE)
  cache.rs      — cache em disco das miniaturas
  favorites.rs  — favoritos em JSON
build-linux.sh
build-windows.ps1
```

## Licença

MIT.
