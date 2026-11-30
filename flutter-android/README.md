# Vistara Muralis — Android (Flutter)

App Android para baixar e aplicar wallpapers em alta qualidade, de 3 fontes.
UI em pt-BR, tema dark (fundo `#0B0B0F`, superfícies/cards `#16161C`,
texto `#F5F5F7`, acento `#7C5CFF`, ciano `#22D3EE`).

> Pasta `rust-desktop/` (Windows/Linux) é um projeto separado e **não** foi tocada.

## O que o app faz

- **Fontes** (seletor em chips na tela inicial e no Explorar):
  - **Wallhaven** — API pública, sem chave (`wallhaven.cc/api/v1/search`).
  - **Bing do dia** — API pública, sem chave
    (`bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR`);
    usa a variante UHD (`urlbase` + `_UHD.jpg`) quando ela existe.
  - **NASA APOD** — `api.nasa.gov/planetary/apod`; sem chave própria
    usa a `DEMO_KEY` (gratuita, limitada) e há campo editável em
    Perfil. Só entram fotos (`media_type == "image"`); vídeos
    são descartados.
- **Busca por texto + estilos** (chips horizontais): Para você, Natureza,
  Minimalista, Espaço, Anime, Abstrato, 4K, Escuro, Neon. Cada estilo mapeia
  para a query do Wallhaven (`lib/styles.dart`); o texto digitado vence o
  estilo. Bing e NASA são "foto do dia" e não aceitam busca por estilo.
- **Qualidade máxima permitida pelo dispositivo**: a resolução em pixels é
  calculada com `MediaQuery.size × devicePixelRatio` e a maior variante que a
  fonte oferece é baixada antes de aplicar (Wallhaven `path` original).
  A resolução aparece no card e no detalhe.
  Qualidade em Perfil: Automática (recomendado) / Original /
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
- **UI** (redesenho 2026-11-30, conceito Vistara Muralis — só visual e
  fontes, o resto não mudou): tema Material 3 em `lib/theme.dart`
  (fundo `#0B0B0F`, superfícies/cards `#16161C`, borda `#262626`,
  texto `#F5F5F7`, acento `#7C5CFF`, ciano `#22D3EE`, cantos 16–20);
  NavigationBar inferior com Home, Explorar, Biblioteca e Perfil;
  Home com título grande, busca, chips de fonte e de categoria, grade
  de 2 colunas e botão flutuante "Surpreenda-me"; Explorar com busca
  por texto (toque longo favorita); Biblioteca com abas Favoritos /
  Baixados / Histórico / Coleções (coleções prontas: Noite chuvosa,
  Paisagens do Brasil, Minimalismo geométrico, Fotos espaciais);
  Detalhe em tela cheia com painel expansível (metadados + prévia em
  formato de celular) e barra fixa Aplicar / Baixar / Favoritar /
  Compartilhar; BottomSheet de aplicar com Tela inicial / Bloqueio /
  Ambas + prévia; Perfil com qualidade, chave da NASA, troca diária
  e sobre. Favoritos salvos de fontes removidas são descartados na
  leitura, sem esvaziar a lista.

## Estrutura

```
flutter-android/
├── pubspec.yaml
├── lib/
│   ├── main.dart                 # Splash + NavigationBar (Home/Explorar/Biblioteca/Perfil)
│   ├── theme.dart                # Tema dark do conceito
│   ├── styles.dart               # 9 estilos + query do Wallhaven + qualidade
│   ├── models/wallpaper.dart     # Modelo normalizado + enum de fontes
│   ├── services/
│   │   ├── wallhaven_service.dart
│   │   ├── bing_service.dart     # Bing do dia (sem chave, UHD quando há)
│   │   ├── nasa_service.dart     # NASA APOD (DEMO_KEY ou chave própria)
│   │   ├── daily_service.dart    # troca automática diária (WorkManager + abertura)
│   │   ├── wallpaper_service.dart# qualidade + baixar + aplicar
│   │   └── favorites_service.dart# favoritos, histórico e settings (SharedPreferences)
│   └── screens/
│       ├── home_screen.dart      # Home (título, busca, chips, grade, Surpreenda-me)
│       ├── explore_screen.dart   # Explorar (busca por texto)
│       ├── library_screen.dart   # Biblioteca (Favoritos/Baixados/Histórico/Coleções)
│       ├── detail_screen.dart    # Detalhe + Aplicar/Baixar/Favoritar/Compartilhar
│       ├── favorites_screen.dart
│       └── settings_screen.dart  # Perfil (qualidade, chave NASA, troca diária)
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

1. Abra o app e escolha a fonte (Wallhaven, Bing do dia ou NASA APOD).
2. Use a busca ou um chip de estilo (ex.: Escuro, Natureza) e toque na imagem.
3. Na tela de detalhe, confira a resolução da imagem e a do aparelho.
4. Toque em **Aplicar** e escolha **Tela inicial**, **Tela de bloqueio** ou
   **Ambas**. O app baixa a maior variante disponível e aplica.
   - **Baixar** salva uma cópia em `Downloads/Vistara Muralis/` sem aplicar.
   - O coração salva o wallpaper em **Favoritos** (também vale o toque longo no card).
   - **Compartilhar** copia o link da fonte para a área de transferência.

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

## Chave da NASA APOD (opcional)

- NASA APOD: crie em <https://api.nasa.gov> (botão "Generate API Key",
  grátis, sem cartão) e cole em Perfil → Troca automática diária →
  NASA APOD. Sem chave própria o app usa a `DEMO_KEY`
  (30 requisições/hora, 50/dia por IP).
- Wallhaven e Bing não precisam de chave. **Nenhuma chave é inventada
  ou embutida no código.**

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
navegar nas fontes atuais). Rode os comandos da seção acima antes de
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

## Verificação do redesenho Android (2026-11-30)

Conceito Vistara Muralis aplicado ao app: tokens (`#0B0B0F`, `#16161C`,
`#F5F5F7`, `#7C5CFF`, ciano `#22D3EE`), Home com chips e "Surpreenda-me",
Explorar, Biblioteca (Favoritos/Baixados/Histórico/Coleções), detalhe em
tela cheia com painel expansível e prévia de celular, e fontes reduzidas
para só Bing, Wallhaven e NASA APOD (Reddit, Openverse, Unsplash e Pexels
removidos — serviços, tela, campos de chave e menções).

Mesma limitação: Flutter/Dart continuam ausentes nesta VM, então
`flutter analyze` **não** foi executado para este redesenho. Verificado aqui:

- ✅ Balanceamento de `{}`/`()`/`[]` em todos os 17 arquivos `.dart` de
  `lib/` + `test/` (script Python ignorando strings e comentários) — sem
  divergência.
- ✅ Nenhuma referência restante a arquivos removidos
  (`reddit_service.dart`, `openverse_service.dart`, `unsplash_service.dart`,
  `pexels_service.dart`, `reddit_screen.dart`) e nenhum uso de
  `WallpaperSource.reddit/openverse/unsplash/pexels`; as únicas menções
  restantes são o campo legado `subreddit` no modelo (parse tolerante de
  favoritos antigos) e o filtro `removedSources` em
  `favorites_service.dart`.
- ✅ `pubspec.yaml`, `build.gradle`, WorkManager/rotação diária e a lógica
  de download/aplicação **não** foram tocados; nenhuma dependência nova
  (Compartilhar copia o link — não usa `share_plus`); `rust-desktop/`
  **não** foi tocado.
- ✅ Favoritos: leitura tolerante por item — só itens de fontes removidas
  ou corrompidos são descartados, sem esvaziar a lista.
- ✅ Teste `wallpaper_model_test.dart` atualizado para os 9 estilos do
  mockup (o teste antigo esperava 15).

**Falta verificar num PC com Flutter:** `flutter pub get`,
`flutter analyze`, `flutter test`, `flutter build apk --release` e o teste
visual no celular (Home com chips, Surpreenda-me, Explorar com toque longo,
Biblioteca com as 4 abas, detalhe com painel e prévia, aplicar nas 3
telas, Baixados e Histórico, e favoritos antigos preservados).
