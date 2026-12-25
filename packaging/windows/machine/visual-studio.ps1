# Visual Studio 2022, where port 80 may be shut.
# Usage: visual-studio.ps1 -Folder downloads -Parts id,id
param(
    [Parameter(Mandatory)] [string] $Folder,
    [Parameter(Mandatory)] [string] $Parts
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

function Get-File($name, $url) {
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile (Join-Path $Folder $name)
}
function Invoke-Certutil {
    certutil.exe @args
    if ($LASTEXITCODE) { throw "certutil $args exited $LASTEXITCODE" }
}

# Windows asks for its signer's issuer and revocation lists over HTTP.
$root = Get-Item Cert:\LocalMachine\Root\3B1EFD3A66EA28B16697394703A72CA340A05BD5
$name = "Microsoft%20Windows%20Code%20Signing%20PCA%202024"
Get-File "root.crl" "https://www.microsoft.com/pki/crl/products/MicRooCerAut_2010-06-23.crl"
Get-File "pca.crt" "https://www.microsoft.com/pkiops/certs/$name.crt"
Get-File "pca.crl" "https://www.microsoft.com/pkiops/crl/$name.crl"
Push-Location $Folder
[IO.File]::WriteAllBytes((Join-Path $Folder "root.crt"), $root.RawData)
$pca = New-Object Security.Cryptography.X509Certificates.X509Certificate2 (Join-Path $Folder "pca.crt")
if ($pca.Issuer -ne $root.Subject -or $pca.Subject -eq $pca.Issuer) { throw "pca.crt is not issued by $($root.Subject)" }
# Checked against a root Windows already trusts; none is added.
Invoke-Certutil -verify root.crl root.crt
Invoke-Certutil -verify pca.crt root.crt
Invoke-Certutil -verify pca.crl pca.crt
Invoke-Certutil -f -addstore CA pca.crt
foreach ($list in "root.crl", "pca.crl") {
    Invoke-Certutil -f -addstore CA $list
    Invoke-Certutil -user -f -addstore CA $list
}
Pop-Location

$setup = Join-Path $Folder "vs_community.exe"
Get-File "vs_community.exe" "https://aka.ms/vs/17/release/vs_community.exe"
$signed = Get-AuthenticodeSignature $setup
"$($signed.Status) $($signed.SignerCertificate.Subject)"
if ($signed.Status -ne "Valid" -or $signed.SignerCertificate.Subject -notmatch "(^|, )O=Microsoft Corporation(,|$)") {
    throw "vs_community.exe: $($signed.Status) $($signed.StatusMessage)"
}
$options = "--quiet", "--wait", "--norestart", "--includeRecommended"
foreach ($part in $Parts -split ",") { $options += "--add", $part }
$done = Start-Process $setup -ArgumentList $options -Wait -PassThru
if ($done.ExitCode -eq 3010) { throw "Visual Studio asks for a restart; restart, then run machine-windows.sh again" }
if ($done.ExitCode) { throw "Visual Studio's setup exited $($done.ExitCode); its logs are in $env:TEMP" }
