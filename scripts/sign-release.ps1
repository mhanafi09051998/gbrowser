$ErrorActionPreference = "Stop"

$keyPath = $env:GBROWSER_MINISIGN_KEY
if (-not $keyPath -or -not (Test-Path -LiteralPath $keyPath)) {
  throw "Set GBROWSER_MINISIGN_KEY to the minisign secret key path"
}
$minisign = Get-Command minisign -ErrorAction SilentlyContinue
$rsign = Get-Command rsign -ErrorAction SilentlyContinue
if (-not $minisign -and -not $rsign) { throw "minisign or rsign (cargo install rsign2) not found in PATH" }

$root = Split-Path -Parent $PSScriptRoot
$distDir = Join-Path $root "dist"
$assets = Get-ChildItem -Path $distDir -File | Where-Object {
  $_.Name -like "GBrowser-Setup-*-x64.exe" -or $_.Name -eq "gbrowser-portable-x64.exe"
}
if (-not $assets) { throw "No release assets in $distDir" }

Push-Location $distDir
foreach ($a in $assets) {
  Write-Output "==> Signing $($a.Name)"
  # -H: prehashed signature (required by the in-app verifier)
  if ($minisign) {
    & $minisign.Source -S -H -s $keyPath -m $a.Name -x "$($a.Name).minisig"
  } else {
    # rsign prehashes by default; -W = key has no password
    & $rsign.Source sign -W -s $keyPath -x "$($a.Name).minisig" $a.Name
  }
  if ($LASTEXITCODE -ne 0) { throw "signing failed for $($a.Name)" }
}

Pop-Location

$lines = Get-ChildItem -Path $distDir -File | Where-Object { $_.Name -ne "SHA256SUMS.txt" } | Sort-Object Name | ForEach-Object {
  "{0}  {1}" -f (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name
}
$lines | Set-Content -Path (Join-Path $distDir "SHA256SUMS.txt") -Encoding ascii
Write-Output "==> Wrote SHA256SUMS.txt"
