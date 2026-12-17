$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
  $cargoToml = Get-Content (Join-Path $root "Cargo.toml") -Raw
  $versionMatch = [regex]::Match($cargoToml, '(?m)^version\s*=\s*"([^"]+)"')
  if (-not $versionMatch.Success) {
    throw "Could not read version from Cargo.toml"
  }
  $version = $versionMatch.Groups[1].Value

  Write-Output "==> Building gbrowser v$version (release)"
  cargo build --release
  if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

  $releaseExe = Join-Path $root "target\release\gbrowser.exe"
  if (-not (Test-Path -LiteralPath $releaseExe)) {
    throw "Expected release binary not found at $releaseExe"
  }

  $distDir = Join-Path $root "dist"
  if (-not (Test-Path -LiteralPath $distDir)) {
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null
  }

  $portableExe = Join-Path $distDir "gbrowser-portable-x64.exe"
  Copy-Item -LiteralPath $releaseExe -Destination $portableExe -Force

  $makensis = $null
  $cmd = Get-Command makensis -ErrorAction SilentlyContinue
  if ($cmd) {
    $makensis = $cmd.Source
  } else {
    $candidates = @(
      "C:\Program Files (x86)\NSIS\makensis.exe",
      "C:\Program Files\NSIS\makensis.exe"
    )
    $candidates += Get-ChildItem -Path "$env:LOCALAPPDATA\tauri" -Filter "makensis.exe" -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }
    $candidates += Get-ChildItem -Path "$env:LOCALAPPDATA" -Directory -Filter "NSIS*" -ErrorAction SilentlyContinue | ForEach-Object { Join-Path $_.FullName "makensis.exe" }
    $makensis = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
  }

  if (-not $makensis) {
    throw "NSIS (makensis.exe) not found. Install NSIS 3 (e.g. 'choco install nsis' or 'winget install NSIS.NSIS') and re-run."
  }

  Write-Output "==> Building Windows 10/11 standalone installer using $makensis"
  & $makensis "/DAPP_VERSION=$version" (Join-Path $root "installer\gbrowser.nsi")
  if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

  $setupExe = Join-Path $distDir "GBrowser-Setup-$version-x64.exe"
  if (-not (Test-Path -LiteralPath $setupExe)) {
    throw "Expected installer not found at $setupExe"
  }

  if ($env:GBROWSER_MINISIGN_KEY) {
    & (Join-Path $PSScriptRoot "sign-release.ps1")
  }

  Write-Output ""
  Write-Output "==> Build artifacts ready:"
  foreach ($f in @($setupExe, $portableExe)) {
    $item = Get-Item -LiteralPath $f
    $hash = (Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash
    Write-Output ("  {0}  ({1:N0} bytes)  SHA256={2}" -f $item.Name, $item.Length, $hash)
  }
} finally {
  Pop-Location
}
