# Vistara Muralis — Android (Flutter)

App Android para baixar e aplicar wallpapers em alta qualidade, de várias fontes.
UI em pt-BR, tema dark OLED (fundo `#000000` puro, cards `#0F0F0F`, texto branco,
acento `#7C5CFF`).

> Pasta `rust-desktop/` (Windows/Linux) é um projeto separado e **não** foi tocada.

## O que o app faz

- **Fontes** (seletor na tela Explorar):
  - **Wallhaven** — API pública, sem chave (`wallhaven.cc/api/v1/search`).
  - **Reddit** — JSON público, sem chave (`reddit.com/r/<sub>/hot.json`,
    User-Agent `VistaraMuralis/1.0`).
  - **Openverse** — API pública, sem chave (`api.openverse.org/v1/images/`).
  - **Unsplash** e **Pexels** — opcionais, com campo de API key em
    Configurações. Sem chave, a fonte fica desabilitada com aviso.
    **Nenhuma chave é inventada ou embutida no código.**
  - **Bing do dia** — API pública, sem chave
    (`bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR`);
    usa a variante UHD (`urlbase` + `_UHD.jpg`) quando ela existe.
  - **NASA APOD** — `api.nasa.gov/planetary/apod`; sem chave própria
    usa a `DEMO_KEY` (gratuita, limitada) e há campo editável em
    Configurações. Só entram fotos (`media_type == "image"`); vídeos
    são descartados.
- **Busca por texto + estilos** (chips horizontais): Todos, Natureza, Cidade,
  Abstrato, Espaço, Minimalista, Anime, Animais, Carros, Praia e Mar,
  Montanhas, AMOLED, Flores, Arquitetura, Tecnologia. Cada estilo mapeia para
  query/tags por fonte (`lib/styles.dart`); o texto digitado vence o estilo.
- **Reddit** (aba própria): seletor de subreddit, ordenação hot/top/new,
  filtro só-imagens (`i.redd.it`, preview, jpg/png/webp; vídeos descartados).
  Lista editável de subreddits (adicionar/remover, salva em
  SharedPreferences). Padrão: `wallpapers`, `wallpaper`, `EarthPorn`,
  `Animewallpaper`, `MobileWallpaper`, `amoledbackgrounds`,
  `DesktopWallpaper`, `wallpapers4k`. Toque no post abre o detalhe em alta
  com o botão Aplicar.
- **Qualidade máxima permitida pelo dispositivo**: a resolução em pixels é
  calculada com `MediaQuery.size × devicePixelRatio` e a maior variante que a
  fonte oferece é baixada antes de aplicar (Wallhaven `path` original, maior
  resolução do preview do Reddit, `url` original do Openverse; no Unsplash,
  `raw` com `w`/`h` da tela). A resolução aparece no card e no detalhe.
  Qualidade em Configurações: Automática (recomendado) / Original /
  Economizar dados.
- **Aplicar**: Tela inicial, Tela de bloqueio ou Ambas
  (`wallpaper_manager_flutter`: `HOME_SCREEN` / `LOCK_SCREEN` / `BOTH_SCREENS`).
- **Baixar**: salva em `Downloads/Vistara Muralis/` (visível na galeria), com
  permissão de armazenamento/fotos pedida na hora.
- **Troca automática diária** (Configurações → "Troca automática
  diária"): com o interruptor ligado, o app aplica sozinho a foto do
  dia — Bing do dia, NASA APOD ou Alternar (dia par = Bing, dia ímpar
  = NASA) — na tela inicial, de bloqueio ou ambas. Se a NASA do dia
  for vídeo, cai para o Bing. Há o botão "Aplicar o de hoje agora" e
  a linha de status com a última troca (data + fonte + título).
  Ver a seção "Troca automática diária" abaixo.
- **UI** (redesenho 2026-11-17, só visual — fontes, busca, estilos,
  Reddit, favoritos, download/aplicar e qualidade não mudaram): tema
  Material 3 completo em `lib/theme.dart` (OLED `#000000`, cards `#161616`,
  borda `#262626`, acento `#7C5CFF`, cantos 16–20); splash com logo em
  gradiente violeta; NavigationBar inferior com 4 destinos rotulados e
  indicador violeta; Explorar com logo + SearchBar grande, fonte em
  dropdown, chips de estilo e cards compartilhados
  (`lib/widgets/wallpaper_card.dart`: selo de resolução, selo da fonte,
  coração de favorito, placeholder cinza + spinner) nas 3 grades;
  estados vazio/erro com ícone, explicação e "Tentar novamente";
  Detalhe com Hero em tela cheia, AppBar transparente, informações com
  ícones e barra inferior fixa (Aplicar grande + Baixar + Favoritar),
  escolha de destino num BottomSheet (Tela inicial / Bloqueio / Ambas)
  e SnackBar "Wallpaper aplicado ✓"; Reddit com campo "Adicionar
  subreddit", chips editáveis de subreddit (✕ remove) e chips hot/top/new;
  Favoritos com estado vazio e botão "Explorar wallpapers";
  Configurações com seções tituladas, qualidade em SegmentedButton,
  API keys com mostrar/ocultar e versão no rodapé.

## Estrutura

```
flutter-android/
├── pubspec.yaml
├── lib/
│   ├── main.dart                 # Splash + BottomNavigationBar (4 abas)
│   ├── theme.dart                # Tema dark OLED
│   ├── styles.dart               # 15 estilos + mapeamento por fonte + qualidade
│   ├── models/wallpaper.dart     # Modelo normalizado + enum de fontes
│   ├── services/
│   │   ├── wallhaven_service.dart
│   │   ├── reddit_service.dart   # hot/top/new/search, só-imagens
│   │   ├── openverse_service.dart
│   │   ├── unsplash_service.dart # exige chave
│   │   ├── pexels_service.dart   # exige chave
│   │   ├── bing_service.dart     # Bing do dia (sem chave, UHD quando há)
│   │   ├── nasa_service.dart     # NASA APOD (DEMO_KEY ou chave própria)
│   │   ├── daily_service.dart    # troca automática diária (WorkManager + abertura)
│   │   ├── wallpaper_service.dart# qualidade + baixar + aplicar
│   │   └── favorites_service.dart# favoritos, subreddits e settings (SharedPreferences)
│   └── screens/
│       ├── home_screen.dart      # Explorar
│       ├── detail_screen.dart    # Detalhe + Aplicar/Baixar/Favoritar
│       ├── reddit_screen.dart    # Reddit + editar subreddits
│       ├── favorites_screen.dart
│       └── settings_screen.dart  # API keys, qualidade, pasta
├── test/wallpaper_model_test.dart
└── android/
    ├── app/src/main/AndroidManifest.xml  # INTERNET, SET_WALLPAPER,
    │                                     # WRITE/READ_EXTERNAL_STORAGE,
    │                                     # READ_MEDIA_IMAGES
    ├── app/build.gradle.kts              # minSdk 21, targetSdk 34
    └── app/src/main/kotlin/com/vistara-muralis/app/MainActivity.kt
```

## Como compilar o APK

Pré-requisitos: Flutter 3.x (SDK Dart `>=3.4.0`), Android SDK (API 34),
JDK 17, um celular Android com depuração USB ou um emulador.

No Windows, o jeito mais fácil é dar dois cliques em **`build-apk.bat`**:
ele confere o Flutter, baixa as dependências (`flutter pub get`), compila
o APK e mostra o caminho e o tamanho no final — e, se tiver um celular
conectado via USB, pergunta se quer instalar direto nele. No Linux/macOS,
o equivalente é:

```bash
cd flutter-android
flutter pub get
flutter analyze        # análise estática
flutter test           # testes (modelo de wallpaper + estilos)
flutter build apk --release
```

O APK fica em `build/app/outputs/flutter-apk/app-release.apk`.

Para rodar direto no celular conectado:

```bash
flutter run
```

### Instalar o APK no celular

1. Copie `app-release.apk` para o celular (USB, Drive, etc.).
2. No celular, toque no APK e permita "Instalar apps desconhecidos" para o
   app usado (Arquivos/navegador), se pedido.
3. Abra o **Vistara Muralis**, conceda a permissão de fotos/armazenamento quando
   baixar ou aplicar o primeiro wallpaper.

> O `build.gradle.kts` de release usa temporariamente a chave de debug
> (`signingConfig = signingConfigs.getByName("debug")`) para facilitar o
> teste. Para publicar na Play Store, gere uma chave de release própria e
> troque essa linha — não publique um APK assinado com a chave de debug.

## Como aplicar um wallpaper no Android

1. Abra o app e escolha a fonte (Wallhaven, Reddit, Openverse…) ou vá à aba
   **Reddit** e escolha um subreddit (ex.: `r/wallpapers`, `r/amoledbackgrounds`).
2. Use a busca ou um chip de estilo (ex.: AMOLED, Natureza) e toque na imagem.
3. Na tela de detalhe, confira a resolução da imagem e a do aparelho.
4. Toque em **Aplicar** e escolha **Tela inicial**, **Tela de bloqueio** ou
   **Ambas**. O app baixa a maior variante disponível e aplica.
   - **Baixar** salva uma cópia em `Downloads/Vistara Muralis/` sem aplicar.
   - O coração salva o wallpaper em **Favoritos**.

## Troca automática diária (Bing e NASA)

Configurações → **Troca automática diária** (`lib/services/daily_service.dart`):

- **Interruptor** liga/desliga (padrão: desligado).
- **Fonte do dia**: Bing do dia, NASA APOD ou **Alternar** (dia par do ano
  usa o Bing, dia ímpar usa a NASA).
- **Aplicar em**: Tela inicial, Tela de bloqueio ou Ambas.
- **Chave da NASA**: campo editável; sem chave salva, usa a `DEMO_KEY`.
- **Aplicar o de hoje agora**: roda a troca na hora (mesmo que já tenha
  trocado hoje).
- **Status**: data, fonte e título da última troca, ou "Nunca trocado".

Como funciona: `DailyService.maybeApplyDaily()` só age se a troca estiver
ligada e ainda não tiver trocado hoje (`daily_last_date` em
SharedPreferences). Busca a imagem do dia da fonte do dia, baixa e aplica
no destino configurado; em sucesso grava `daily_last_date` /
`daily_last_source` / `daily_last_title`. Em falha (sem rede, API fora,
vídeo na NASA sem fallback), só registra o erro e tenta na próxima
verificação — nunca quebra o app. Se a NASA do dia for vídeo, o serviço
volta até 3 dias e, se não achar foto, cai para o Bing do dia.

Agendamento (duas frentes, de propósito):

1. **WorkManager** (`workmanager: ^0.5.2`, registrado em `main.dart`):
   tarefa periódica de 24h (`vistara-muralis-daily`) com rede, cujo callback chama
   `maybeApplyDaily()`.
2. **Verificação na abertura do app** (`HomeShell.initState`): chama
   `maybeApplyDaily()` toda vez que o app abre. Esse é o caminho
   confiável — o WorkManager pode atrasar.

Detalhe de API: a NASA APOD com `count=N` devolve N imagens **aleatórias**,
não as mais recentes — por isso `fetchRecent()` usa `start_date`/`end_date`
(últimos 7 dias). O Bing usa `urlbase` + `_UHD.jpg` quando a variante UHD
existe (verificado com HEAD); senão usa a URL padrão 1920x1080.

## Chaves de API (opcional)

- Unsplash: crie em <https://unsplash.com/developers> (Access Key) e cole em
  Configurações → Unsplash.
- Pexels: crie em <https://www.pexels.com/api/> e cole em
  Configurações → Pexels.
- NASA APOD: crie em <https://api.nasa.gov> (grátis, sem cartão) e cole
  em Configurações → Troca automática diária → NASA APOD. Sem chave
  própria o app usa a `DEMO_KEY` (30 requisições/hora, 50/dia por IP).
- Sem chave, Unsplash e Pexels mostram o aviso de desabilitada; Wallhaven,
  Reddit, Openverse e Bing continuam funcionando.

## Verificação — estado honesto

**Nesta VM não há Flutter nem Dart instalados** (`flutter` / `dart`:
`command not found`; nada em `/opt`, `/usr/lib` ou no `PATH`), por isso:

- ❌ `flutter analyze` / `dart analyze` — **não executado** (sem SDK).
- ❌ `flutter test` — **não executado** (sem SDK).
- ❌ `flutter build apk` / APK — **não gerado**. Nenhum APK foi produzido
  nem instalado; não há arquivo `app-release.apk` neste projeto.
- ✅ Verificado aqui: `pubspec.yaml` é YAML válido (dependências e
  `environment` lidos por `python3 -c yaml.safe_load`); balanceamento de
  `{}`/`()`/`[]` em todos os 17 arquivos `.dart` (sem divergência); todos os
  imports relativos e `package:vistara_muralis/...` apontam para arquivos existentes;
  correção aplicada de dois erros que quebrariam a compilação
  (`Icons.reddit` não existe no Material Icons → `Icons.forum`; membro
  `static` dentro de `extension` não é permitido em Dart → movido para
  método estático do `enum DownloadQuality`).

**Falta verificar num PC com Flutter instalado:** `flutter pub get`,
`flutter analyze`, `flutter test` e `flutter build apk --release`, além do
teste real no celular (baixar, aplicar em tela inicial/bloqueio/ambas e
abrir um post do Reddit em alta). Rode os comandos da seção acima antes de
distribuir o APK.

## Verificação do redesenho de UI (2026-11-17)

Mesma limitação: Flutter/Dart continuam ausentes nesta VM, então
`flutter analyze` **não** foi executado para o redesenho. Verificado aqui:

- ✅ Balanceamento de `{}`/`()`/`[]` em todos os `.dart` de `lib/`
  (script Python ignorando strings e comentários) — sem divergência.
- ✅ Todos os imports relativos e `package:vistara_muralis/...` apontam para
  arquivos existentes; `cached_network_image` só em `detail_screen.dart`
  e `widgets/wallpaper_card.dart`.
- ✅ Nenhuma referência restante ao que foi removido (`BottomNavigationBar`,
  `SimpleDialog` de aplicar, diálogo de editar subreddits, `RadioListTile`).
- ✅ `pubspec.yaml` **não** foi alterado (nenhuma dependência nova) e
  `rust-desktop/` **não** foi tocado; nenhuma assinatura de serviço,
  fonte, busca, estilo, favorito, download ou aplicação foi mudada —
  só widgets e layout.
- ✅ Widgets usados são todos do Flutter 3.10+ / dos pacotes já
  declarados (`NavigationBar`, `SearchBar`, `SegmentedButton`,
  `FilledButton.tonalIcon`, `IconButton.outlined`, `InputChip`,
  `showModalBottomSheet` com `showDragHandle`).

**Falta verificar num PC com Flutter:** `flutter analyze` (o redesenho
usa `NavigationBar`, `SearchBar` e `SegmentedButton`, que exigem
Flutter 3.10+), `flutter test`, `flutter build apk --release` e o teste
visual no celular (grades, BottomSheet de aplicar, SnackBar e navegação).

## Verificação da troca automática diária (Bing + NASA)

Mesma limitação: Flutter/Dart continuam ausentes nesta VM, então
`flutter analyze` **não** foi executado para esta entrega. Verificado aqui:

- ✅ Balanceamento de `{}`/`()`/`[]` nos arquivos `.dart` criados e
  alterados (`bing_service.dart`, `nasa_service.dart`, `daily_service.dart`,
  `main.dart`, `home_screen.dart`, `settings_screen.dart`,
  `models/wallpaper.dart`, `styles.dart`) — sem divergência.
- ✅ Todos os imports relativos e `package:vistara_muralis/...` apontam para
  arquivos existentes; `package:workmanager/workmanager.dart` foi
  adicionado ao `pubspec.yaml` (`workmanager: ^0.5.2`, compatível com
  Dart `>=3.4.0` e Flutter `>=3.22.0` do projeto).
- ✅ `minSdk` subiu de 21 para 23 em `android/app/build.gradle.kts`
  (mínimo do WorkManager / androidx.work 2.9+ — Android 6.0+).
- ✅ Nenhuma outra assinatura de serviço, fonte, busca, estilo, favorito,
  download ou aplicação foi mudada; `rust-desktop/` não foi tocado.

**Limite honesto:** a troca automática depende do app abrir ou do
WorkManager rodar. No Android 12+, para a troca ser pontual, pode ser
necessário tirar o Vistara Muralis da otimização de bateria (Configurações do
sistema → Apps → Vistara Muralis → Bateria → Sem restrições) — o app avisa isso
na própria tela de Configurações.

**Falta verificar num PC com Flutter:** `flutter pub get` (resolver o
`workmanager`), `flutter analyze`, `flutter test`,
`flutter build apk --release` e o teste real no celular: navegar nas
fontes Bing e NASA, ligar a troca diária, tocar em "Aplicar o de hoje
agora", fechar e reabrir o app (não deve trocar duas vezes no mesmo dia)
e confirmar a troca em segundo plano no dia seguinte.
