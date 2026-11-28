# Vistara Muralis — Wallpapers em alta qualidade

App de wallpapers para **Windows e Linux (Rust)** e **Android (Flutter)**, em pt-BR, com tema dark OLED puro (`#000000`).

## O que faz

- **Fontes:** Wallhaven, Reddit, Openverse — sem chave, funcionam direto. Unsplash e Pexels — opcionais, com campo para a sua API key nas Configurações (sem chave a fonte fica desabilitada, nunca há chave embutida).
- **Busca e estilos:** busca por texto + 15 estilos — Natureza, Cidade, Abstrato, Espaço, Minimalista, Anime, Animais, Carros, Praia e Mar, Montanhas, AMOLED, Flores, Arquitetura, Tecnologia.
- **Reddit:** aba dedicada com subreddits editáveis. Padrão: `wallpapers`, `wallpaper`, `EarthPorn`, `Animewallpaper`, `MobileWallpaper`, `amoledbackgrounds`, `DesktopWallpaper`, `wallpapers4k`. Ordem hot/top/new, só imagens.
- **Qualidade máxima do dispositivo:** detecta a resolução da tela e baixa a maior variante que cobre ela (Wallhaven original, maior preview do Reddit, original do Openverse). A resolução aparece no card e no detalhe.
- **Favoritos** persistidos, **baixar** para `Pictures/Vistara Muralis` (desktop) ou `Downloads/Vistara Muralis` (Android) e **aplicar** como papel de parede.
- **Troca automática diária:** fontes **Bing do dia** e **NASA APOD** (navegáveis também no Explorar). Nas Configurações dá para ligar a troca diária e escolher Bing, NASA ou alternar um dia cada. NASA usa a chave gratuita `DEMO_KEY` por padrão; crie a sua em https://api.nasa.gov se der limite. No desktop a troca é verificada na abertura e de hora em hora com o app aberto; no Android, na abertura + tarefa diária em segundo plano (WorkManager, pode atrasar com otimização de bateria).
- **Rodar em 2º plano (desktop):** ícone na bandeja do sistema com menu Abrir / Aplicar o de hoje / Sair; fechar a janela minimiza para a bandeja e a troca diária continua; opção de iniciar com o sistema (Windows: chave Run; Linux: `~/.config/autostart/vistara-muralis.desktop`). No Linux a bandeja precisa de suporte a StatusNotifier/AppIndicator (no GNOME puro pode precisar da extensão AppIndicator).

## Pastas

- `rust-desktop/` — Windows + Linux, Rust + eframe/egui. `cargo check` passou sem erros nem warnings (Linux, 2026-11-16). Veja o `README.md` de lá para compilar.
- `flutter-android/` — Android, Flutter 3.x. Veja o `README.md` de lá para gerar o APK.

## Compilar rápido

Desktop (Linux):
```bash
cd rust-desktop
./build-linux.sh
./target/release/vistara-muralis
```

Desktop (Windows, no Windows com Rust MSVC):
```powershell
cd rust-desktop
.\build-windows.ps1
.\target\release\vistara-muralis.exe
```

Android (num PC com Flutter):
```bash
cd flutter-android
flutter pub get
flutter build apk --release
```

> **Pré-requisito do APK:** o `flutter build apk` precisa do **Android SDK**.
> Se der `No Android SDK found`, instale o [Android Studio](https://developer.android.com/studio)
> (ele instala o SDK em `%LOCALAPPDATA%\Android\Sdk`), abra o SDK Manager e
> instale a plataforma **Android 14 (API 34)** e o **Android SDK Command-line Tools**.
> Depois aponte o Flutter para o SDK (num PowerShell novo):
> ```powershell
> flutter config --android-sdk "$env:LOCALAPPDATA\Android\Sdk"
> flutter doctor --android-licenses
> flutter doctor
> ```
> O `flutter doctor` precisa mostrar a linha da toolchain Android com ✓.
> O APK sai em `build\app\outputs\flutter-apk\app-release.apk`.

## Arch Linux (pacote / AUR)

O pacote `vistara-muralis-git` está em `packaging/arch/` (PKGBUILD + .SRCINFO). Para gerar e instalar no seu Arch:

```bash
cd packaging/arch
makepkg -si
```

O `makepkg -si` baixa o código do GitHub, compila com cargo e instala o pacote (binário em `/usr/bin/vistara-muralis`, atalho no menu e ícone). Para publicar no AUR, o repositório no GitHub precisa estar **público** (hoje está privado — um pacote do AUR tem que ser compilável por qualquer um); depois é só subir o PKGBUILD + .SRCINFO para o AUR com o nome `vistara-muralis-git`.

## Limites honestos

- O `cargo check` do desktop foi validado no Linux; a compilação Windows precisa rodar num Windows com toolchain MSVC (o script está pronto, não foi testado aqui).
- Flutter/Dart não existem nesta VM, então `flutter analyze` e o APK **não** foram gerados aqui — o código foi revisado (imports, chaves, sintaxe) e dois erros foram corrigidos, mas rode `flutter pub get` + `flutter analyze` antes de confiar no build.
- Nenhum dos dois apps foi executado com interface aqui; as chamadas de rede (Wallhaven/Reddit/Openverse) não foram testadas ao vivo.
- Unsplash/Pexels exigem API key própria, gratuita, criada nos sites deles.
