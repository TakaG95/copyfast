# Firma l'eseguibile con il certificato self-signed presente nello store utente.
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sign.ps1 [-Exe path\copyfast.exe]
# Nessuna password: si usa il certificato gia' presente in Cert:\CurrentUser\My con la sua chiave privata.

param(
    [string]$Exe = (Join-Path $PSScriptRoot "..\dist\copyfast.exe")
)

$ErrorActionPreference = "Stop"
$subject = "CN=TakaDev CopyFast (self-signed)"

if (-not (Test-Path -LiteralPath $Exe)) {
    throw "Eseguibile non trovato: $Exe. Esegui prima scripts\build.ps1 oppure copia l'exe in dist\."
}
$Exe = (Resolve-Path -LiteralPath $Exe).Path

$cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq $subject -and $_.HasPrivateKey } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    throw "Certificato '$subject' non trovato nello store utente. Esegui prima scripts\make-cert.ps1"
}

Write-Host "Firma di $Exe"
Write-Host "Certificato: $($cert.Subject) [$($cert.Thumbprint)]"

# Set-AuthenticodeSignature usa SHA256 di default per i certificati con chiave SHA256.
$sig = Set-AuthenticodeSignature -LiteralPath $Exe -Certificate $cert -HashAlgorithm SHA256

if ($sig.Status -ne "Valid") {
    Write-Host "Stato firma: $($sig.Status) - $($sig.StatusMessage)"
    # Su Windows lo stato puo' essere "UnknownError" perche' il certificato self-signed
    # non e' (ancora) tra le radici attendibili: la firma e' comunque applicata.
    if ($sig.SignerCertificate -eq $null) {
        throw "Firma non applicata: $($sig.StatusMessage)"
    }
}

$ver = Get-AuthenticodeSignature -LiteralPath $Exe
Write-Host "Stato verifica: $($ver.Status)"
Write-Host "Firmatario   : $($ver.SignerCertificate.Subject)"
Write-Host "Thumbprint   : $($ver.SignerCertificate.Thumbprint)"
Write-Host "Hash         : $($ver.SignatureType) / $($ver.SignerCertificate.SignatureAlgorithm.FriendlyName)"
