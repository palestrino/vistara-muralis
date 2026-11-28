# Vistara Muralis — build de release no Windows (PowerShell).
# Pré-requisito: Rust toolchain MSVC instalada (https://rustup.rs)
# + Visual Studio Build Tools com a carga "Desktop development with C++".
# O build é forçado para o target MSVC: o target GNU (x86_64-pc-windows-gnu)
# exige gcc.exe/dlltool do MinGW e quebra o build com:
#   "failed to find tool gcc.exe" / "error calling dlltool 'dlltool.exe'".
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo não encontrado. Instale o Rust em https://rustup.rs (toolchain MSVC)."
    exit 1
}

# Mostra qual toolchain está ativa e garante MSVC nesta pasta.
rustup show
$hostTriple = (rustc -vV | Select-String "host:").ToString()
Write-Host "rustc host: $hostTriple"
if ($hostTriple -notlike "*msvc*") {
    Write-Host "A toolchain ativa não é MSVC. Forçando MSVC nesta pasta..."
    rustup toolchain install stable-x86_64-pc-windows-msvc
    rustup override set stable-x86_64-pc-windows-msvc
}

cargo build --release --target x86_64-pc-windows-msvc
Write-Host ""
Write-Host "Pronto: .\target\x86_64-pc-windows-msvc\release\vistara-muralis.exe"
