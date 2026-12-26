# Crea (se non esiste gia') un certificato di code-signing self-signed per TakaDev
# nello store dell'utente corrente (Cert:\CurrentUser\My) ed esporta la parte
# pubblica (.cer) nella cartella cert\ del progetto.
# La chiave privata resta SOLO nello store dell'utente, non viene esportata.
# Nessuna password, nessun dato di pagamento, nessun acquisto.

$ErrorActionPreference = "Stop"
$subject = "CN=TakaDev CopyFast (self-signed)"
$certDir = Join-Path $PSScriptRoot "..\cert"
New-Item -ItemType Directory -Force -Path $certDir | Out-Null

$cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq $subject -and $_.HasPrivateKey } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    Write-Host "Creo un nuovo certificato di code-signing self-signed..."
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $subject `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -KeyAlgorithm RSA `
        -KeyLength 3072 `
        -HashAlgorithm SHA256 `
        -NotAfter (Get-Date).AddYears(3) `
        -KeyExportPolicy NonExportable `
        -KeyUsage DigitalSignature `
        -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3")
} else {
    Write-Host "Certificato gia' presente nello store."
}

$cerPath = Join-Path $certDir "copyfast-selfsigned.cer"
Export-Certificate -Cert $cert -FilePath $cerPath -Type CERT -Force | Out-Null

Write-Host "Soggetto   : $($cert.Subject)"
Write-Host "Thumbprint : $($cert.Thumbprint)"
Write-Host "Scadenza   : $($cert.NotAfter)"
Write-Host "Certificato pubblico esportato in: $((Resolve-Path $cerPath).Path)"
Write-Host "Chiave privata: resta nello store utente (CurrentUser\My), non esportata."
