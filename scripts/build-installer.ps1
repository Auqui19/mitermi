param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Versión desde Cargo.toml para nombrar el instalador.
$cargoToml = Get-Content (Join-Path $root "Cargo.toml") -Raw
if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
    $version = $Matches[1]
} else {
    $version = "0.1.0"
}

if (-not $SkipBuild) {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release falló"
    }
}

$iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
    $candidates = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $iscc) {
    throw "No se encontró Inno Setup (ISCC.exe). Instálalo con: winget install --id JRSoftware.InnoSetup -e"
}

& $iscc "/DMyAppVersion=$version" (Join-Path $root "installer\mitermi.iss")
if ($LASTEXITCODE -ne 0) {
    throw "ISCC falló con código $LASTEXITCODE"
}

$installer = Join-Path $root "dist\mitermi-setup-$version.exe"
if (-not (Test-Path $installer)) {
    throw "No se generó el instalador esperado: $installer"
}

# Limpia instaladores antiguos de dist\ (deja solo el de esta versión).
$keep = (Get-Item $installer).FullName
Get-ChildItem (Join-Path $root "dist") -Filter "mitermi-setup-*.exe" -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -ne $keep } |
    ForEach-Object {
        Remove-Item $_.FullName -Force
        Write-Host "Instalador antiguo eliminado: $($_.Name)"
    }

$size = "{0:N1} MB" -f ((Get-Item $installer).Length / 1MB)
Write-Host "Instalador listo: $installer ($size)"
