# Patches para compatibilidade com Windows Vista

O exe normal do Vistara Muralis (target `x86_64-pc-windows-msvc`, Rust estável)
não carrega no Windows Vista: o loader falha com "Ponto de entrada não
encontrado" porque o binário importa funções que só existem no Win7+.

O exe compatível com Vista é cross-compilado nesta VM (Linux) com o
target `x86_64-win7-windows-gnu` + std compilada da fonte. A prova de
compatibilidade é a tabela de imports do exe: `x86_64-w64-mingw32-objdump -p
vistara-muralis.exe` não pode conter nenhuma função Win7+ (ver lista abaixo).

## Como reproduzir o build

Pré-requisitos (nesta VM): Rust nightly + `rust-src`, MinGW
(`gcc-mingw-w64-x86-64`), target `x86_64-win7-windows-gnu`.

```sh
# 1. Patch do std (só existe no target win7; ver std-vista-waitable-timer.patch)
cd $(rustc --print sysroot --toolchain nightly)/lib/rustlib/src/rust
patch -p1 < rust-desktop/patches/std-vista-waitable-timer.patch

# 2. Build (o -Zbuild-std compila a std com o patch + o compat do target win7)
cd rust-desktop
cargo +nightly build -Zbuild-std --target x86_64-win7-windows-gnu --release
# exe em target/x86_64-win7-windows-gnu/release/vistara-muralis.exe
```

## O que foi corrigido (e onde)

O target `win7` faz a std resolver em runtime (ou trocar por fallback) as
funções Win8+ dela: `GetSystemTimePreciseAsFileTime` -> `GetSystemTimeAsFileTime`,
`ProcessPrng` -> `BCryptGenRandom`, `WaitOnAddress` -> carregamento dinâmico,
`GetHostNameW` -> fallback. O resto precisou de patch nos crates:

| Função (mínimo) | Quem chamava | Correção |
|---|---|---|
| `SetThreadErrorMode` (Win7+) | libloading 0.8.9 (via glutin) | `vendor/libloading`: resolve em runtime, fallback `SetErrorMode` |
| `CreateWaitableTimerExW` (Win7+) | std `thread::sleep` | `std-vista-waitable-timer.patch`: usa `CreateWaitableTimerW` (Vista+) |
| `CreateWaitableTimerExW` (Win7+) | winit 0.30.13 `create_high_resolution_timer` | `vendor/winit`: usa `CreateWaitableTimerW` |
| `SetWindowDisplayAffinity` (Win7+) | winit `set_content_protected` | `vendor/winit`: resolve em runtime, vira no-op sem ela |
| `RegisterTouchWindow`, `GetTouchInputInfo`, `CloseTouchInputHandle` (Win7+) | winit (toque) | `vendor/winit`: resolve em runtime, ignora toque sem elas |
| `PathCchStripPrefix` (Win8+) | arboard 3.7.0 (área de transferência) | `vendor/arboard`: remove o prefixo `\\?\` em Rust puro |
| `Shell_NotifyIconGetRect` (Win7+) | tray-icon 0.20.1 (retângulo do ícone) | `vendor/tray-icon`: resolve em runtime, retorna None sem ela |
| `GetQueuedCompletionStatusEx` (Win7+) | mio 1.2.5 (via tokio) | `vendor/mio`: usa `GetQueuedCompletionStatus` (XP+) em loop |
| `CoTaskMemFree` (ole32.dll no Vista, combase.dll no Win8+) | dirs-sys 0.5.0 (via dirs 6) `known_folder` | `vendor/dirs-sys`: resolve em runtime a partir de ole32.dll (existe em todo Windows) |
| `UiaLookupId`, `UiaGetReservedNotSupportedValue` (Win7+) | accesskit_windows (via eframe) | eframe sem a feature `accesskit` no Cargo.toml |
| `RoOriginateErrorW` (Win8+) | windows-result (via accesskit_windows) | idem (some junto com o accesskit) |

Também: `dirs` 5 -> 6 (o 5 puxava `windows-sys 0.48`, cujo `build.rs`
só emite o caminho da lib para o target `pc-windows-gnu` e quebra o link
do target `win7`).

## Efeitos colaterais (aceitos)

- O app perde o suporte a leitor de tela (accesskit removido).
- `thread::sleep` e o timer do winit perdem a precisão extra do Win10 1803+
  (resolução normal do timer, ~15 ms, em vez de ~0,5 ms).
- O menu da bandeja no Vista usa a posição do cursor (sem o retângulo do ícone).
- Toque e proteção de conteúdo não funcionam no Vista (não existem lá).

## Limites honestos

- A tabela de imports prova que o exe CARREGA no Vista. O comportamento em
  tempo de execução (janela, OpenGL, bandeja) só se confirma testando no PC
  Vista de verdade.
- O exe entregue é o build GNU (MinGW), não o MSVC. Ele usa `msvcrt.dll`
  (presente em todo Windows) e não precisa do redistribuível do Visual C++.
