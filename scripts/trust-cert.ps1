# Installa il certificato pubblico di CopyFast come attendibile per l'utente corrente.
# Dopo questo passaggio Windows considera valida la firma self-signed di CopyFast.
# (Serve solo il file pubblico cert\copyfast-selfsigned.cer; non richiede admin.)
# Per rimuoverlo: vedi README, sezione "Firma self-signed".

$ErrorActionPreference = "Stop"
$cer = Join-Path $PSScriptRoot "..\cert\copyfast-selfsigned.cer"
if (-not (Test-Path -LiteralPath $cer)) { throw "Certificato non trovato: $cer" }

Import-Certificate -FilePath $cer -CertStoreLocation "Cert:\CurrentUser\Root" | Out-Null
Import-Certificate -FilePath $cer -CertStoreLocation "Cert:\CurrentUser\TrustedPublisher" | Out-Null

Write-Host "Certificato installato in:"
Write-Host "  - Autorita' di certificazione radice attendibili (utente corrente)"
Write-Host "  - Editori attendibili (utente corrente)"
Write-Host "Riavvia Esplora risorse se l'avviso non sparisce subito."
