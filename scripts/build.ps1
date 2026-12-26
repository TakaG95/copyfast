# Compila CopyFast in release (x64, LTO, ottimizzato), copia l'exe in dist\ e lo firma.
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build.ps1

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Push-Location $root
try {
    $cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (-not (Test-Path $cargo)) { $cargo = "cargo" }

    if (-not (Test-Path (Join-Path $root "cert\copyfast-selfsigned.cer"))) {
        & (Join-Path $PSScriptRoot "make-cert.ps1")
    }

    Write-Host "== cargo build --release =="
    & $cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "Build fallita (exit $LASTEXITCODE)" }

    $built = Join-Path $root "target\x86_64-pc-windows-gnu\release\copyfast.exe"
    if (-not (Test-Path $built)) { throw "Eseguibile non trovato: $built" }

    $dist = Join-Path $root "dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item -LiteralPath $built -Destination (Join-Path $dist "copyfast.exe") -Force

    & (Join-Path $PSScriptRoot "sign.ps1") -Exe (Join-Path $dist "copyfast.exe")
}
finally {
    Pop-Location
}
