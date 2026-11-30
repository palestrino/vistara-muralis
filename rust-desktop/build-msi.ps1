# Empacota o Vistara Muralis em um instalador .msi (WiX Toolset v3 + cargo-wix).
# Este script prepara tudo sozinho, então basta rodar e esperar o MSI:
#   - instala o cargo-wix (se faltar);
#   - garante o target MSVC do Rust (x86_64-pc-windows-msvc);
#   - acha o WiX Toolset v3 (candle.exe) no PATH ou no lugar padrão de
#     instalação; se não achar, baixa só os binários do WiX v3.14.1
#     (não precisa de administrador) e os coloca no PATH do usuário
#     e no PATH desta sessão.
# Uso: .\build-msi.ps1
# Saída: target\wix\vistara-muralis-1.0.0-x86_64.msi

$ErrorActionPreference = "Stop"

$WixVersion = "3.14.1"
$WixTag = "wix3141rtm"
$WixDir = Join-Path $env:LOCALAPPDATA "VistaraMuralis\wix314"
$WixZip = Join-Path $env:TEMP "wix314-binaries.zip"
$WixUrl = "https://github.com/wixtoolset/wix3/releases/download/$WixTag/wix314-binaries.zip"
$WixManualUrl = "https://wixtoolset.org/releases/v3-14-1/"

function Test-Command($name) { $null -ne (Get-Command $name -ErrorAction SilentlyContinue) }

# 1. Rust precisa estar instalado (o script não instala o Rust).
if (-not (Test-Command cargo)) {
    Write-Host "ERRO: o Rust (cargo) não foi encontrado no PATH." -ForegroundColor Red
    Write-Host "Instala o Rust em https://rustup.rs/ e abre um novo PowerShell."
    exit 1
}

# 2. Target MSVC (o MSI usa o exe MSVC, não o GNU/Vista).
if (-not (rustup target list --installed -match "x86_64-pc-windows-msvc")) {
    Write-Host "Adicionando o target x86_64-pc-windows-msvc..."
    rustup target add x86_64-pc-windows-msvc
}

# 3. cargo-wix (instala sozinho se faltar).
if (-not (Test-Command cargo-wix)) {
    Write-Host "Instalando cargo-wix..."
    cargo install cargo-wix
}

# 4. WiX v3 (candle.exe): procura no PATH, no lugar padrão de instalação
#    e na pasta local deste script; se não achar, baixa os binários.
function Find-WixBin {
    if (Test-Command candle.exe) { return (Split-Path (Get-Command candle.exe).Source) }
    foreach ($p in @(
        "${env:ProgramFiles(x86)}\WiX Toolset v3.14\bin",
        "$env:ProgramFiles\WiX Toolset v3.14\bin",
        $WixDir
    )) {
        if (Test-Path (Join-Path $p "candle.exe")) { return $p }
    }
    return $null
}

$wixBin = Find-WixBin
if (-not $wixBin) {
    Write-Host "WiX Toolset v3 não encontrado — baixando os binários (v$WixVersion)..."
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    try {
        Invoke-WebRequest -Uri $WixUrl -OutFile $WixZip -UseBasicParsing
    } catch {
        Write-Host "ERRO: não consegui baixar o WiX. Baixa e instala manualmente em $WixManualUrl e roda o script de novo." -ForegroundColor Red
        exit 1
    }
    New-Item -ItemType Directory -Force -Path $WixDir | Out-Null
    Expand-Archive -Path $WixZip -DestinationPath $WixDir -Force
    Remove-Item $WixZip -Force
    $found = Get-ChildItem -Path $WixDir -Filter "candle.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $found) {
        Write-Host "ERRO: baixei o WiX mas não achei o candle.exe. Instala manualmente em $WixManualUrl e roda o script de novo." -ForegroundColor Red
        exit 1
    }
    $wixBin = $found.DirectoryName
    Write-Host "WiX baixado em: $wixBin"
}

# 5. Coloca o WiX no PATH: nesta sessão e permanentemente (PATH do usuário,
#    que vale para os próximos PowerShell sem precisar de administrador).
if ($env:Path -notlike "*$wixBin*") {
    $env:Path = "$env:Path;$wixBin"
}
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$wixBin*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$wixBin", "User")
    Write-Host "WiX adicionado ao PATH do usuário: $wixBin"
}

if (-not (Test-Command candle.exe)) {
    Write-Host "ERRO: WiX Toolset v3 não encontrado no PATH mesmo após a instalação." -ForegroundColor Red
    Write-Host "Instala manualmente em $WixManualUrl e abre um novo PowerShell."
    exit 1
}

cargo wix --target x86_64-pc-windows-msvc
Write-Host ""
Write-Host "MSI gerado em: target\wix\vistara-muralis-1.0.0-x86_64.msi"
