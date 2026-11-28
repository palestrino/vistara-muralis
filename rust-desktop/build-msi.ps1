# Empacota o Vistara Muralis em um instalador .msi (WiX Toolset v3 + cargo-wix).
# Pré-requisitos (só na primeira vez):
#   - WiX Toolset v3.14: baixe o wix314.exe em https://wixtoolset.org/releases/v3-14-1/
#     (precisa ser o v3; o v4 usa outro formato e o cargo-wix espera o v3)
#   - cargo-wix (este script instala sozinho se faltar)
# Uso: .\build-msi.ps1
# Saída: target\wix\vistara-muralis-1.0.0-x86_64.msi

$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo-wix -ErrorAction SilentlyContinue)) {
    Write-Host "Instalando cargo-wix..."
    cargo install cargo-wix
}

if (-not (Get-Command candle.exe -ErrorAction SilentlyContinue)) {
    Write-Host "ERRO: WiX Toolset v3 não encontrado no PATH." -ForegroundColor Red
    Write-Host "Instala o WiX Toolset v3.14 em https://wixtoolset.org/releases/v3-14-1/ e abre um novo PowerShell."
    exit 1
}

cargo wix --target x86_64-pc-windows-msvc
Write-Host ""
Write-Host "MSI gerado em: target\wix\vistara-muralis-1.0.0-x86_64.msi"
