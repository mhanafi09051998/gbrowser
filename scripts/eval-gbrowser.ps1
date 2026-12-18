param(
  [switch]$SkipReleaseBuild
)
$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
  $d1 = 0.0; $d2 = 0.0; $d3 = 0.0; $d4 = 0.0; $d5 = 0.0; $d6 = 0.0; $d7 = 0.0; $d8 = 0.0

  # D1: Unit tests (15 pts)
  $testOut = cargo test --quiet 2>&1 | Out-String
  $testExit = $LASTEXITCODE
  $passed = 0
  if ($testOut -match '(\d+)\s+passed') { $passed = [int]$matches[1] }
  if ($testExit -eq 0) {
    $d1 = 8.0 + [math]::Round((7.0 * [math]::Min($passed, 160) / 160.0), 2)
  }

  # D2: Clippy + <=300 line cap (10 pts)
  $null = cargo clippy --all-targets -- -D warnings 2>&1
  if ($LASTEXITCODE -eq 0) { $d2 += 6.0 }
  $over = Get-ChildItem -Path src -Recurse -File | Where-Object {
    (Get-Content $_.FullName | Measure-Object -Line).Lines -gt 300
  }
  if (-not $over) { $d2 += 4.0 }

  # D3: Hot-path zero disk I/O + bench_* + release binary size (15 pts)
  $uiSync = Get-Content src\ui_sync.rs -Raw
  if ($uiSync -notmatch 'detect_browsers|list_profiles|privacy\.user_rules_text|privacy\.custom_lists') {
    $d3 += 5.0
  }
  if (-not $SkipReleaseBuild) {
    $benchOut = cargo test --release bench_ -- --nocapture 2>&1 | Out-String
    if ($LASTEXITCODE -eq 0 -and ($benchOut -match '(\d+)\s+passed') -and [int]$matches[1] -ge 3) {
      $d3 += 5.0
    }
    $null = cargo build --release 2>&1
  }
  $exe = Get-Item target\release\gbrowser.exe -ErrorAction SilentlyContinue
  $mb = if ($exe) { [math]::Round($exe.Length / 1MB, 2) } else { 99.0 }
  if ($mb -le 9.8) { $d3 += 5.0 }
  elseif ($mb -le 10.6) { $d3 += 4.0 }
  elseif ($mb -le 11.5) { $d3 += 3.0 }
  elseif ($exe) { $d3 += 2.0 }

  # D4: Privacy & Tracking Defense (15 pts)
  $omni = Get-Content src\omnibox.rs -Raw
  $tpBlock = ([regex]::Match($omni, '(?s)const TRACKING_PARAMS:.*?=\s*&\[(.*?)\];')).Groups[1].Value
  $tpCount = ([regex]::Matches($tpBlock, '"[^"]+"')).Count
  if ($tpCount -ge 40) { $d4 += 4.0 } elseif ($tpCount -ge 15) { $d4 += 2.0 }
  $shields = Get-Content src\webview_shields.rs -Raw
  $fp = Get-Content src\privacy\fingerprint.rs -Raw
  if ($shields -match 'Sec-GPC') { $d4 += 2.0 }
  if ($fp -match 'globalPrivacyControl') { $d4 += 2.0 }
  $uiAll = (Get-ChildItem src\ui -Recurse -File | ForEach-Object { Get-Content $_.FullName -Raw -Encoding UTF8 }) -join "`n"
  if ($omni -match 'fn is_suspicious_idn' -and $uiAll -match 'is_suspicious_idn|Punycode') { $d4 += 3.0 }
  $allSrc = (Get-ChildItem src -Recurse -File | ForEach-Object { Get-Content $_.FullName -Raw }) -join "`n"
  if ($allSrc -match 'doh_mode' -and $allSrc -match 'proxy_server' -and $allSrc -match 'block_webrtc_leak' -and $allSrc -match 'StartElementPicker' -and $allSrc -match 'SetSitePermission' -and $allSrc -match 'add_custom_list') {
    $d4 += 4.0
  }

  # D5: Memory & Resource Control (15 pts)
  $mem = Get-Content src\memory.rs -Raw
  $shell = Get-Content src\shell\app.rs -Raw
  if ($mem -match 'fn set_eco_qos' -and $shell -match 'set_eco_qos') { $d5 += 4.0 }
  if ($mem -match 'fn trim_working_set' -and $shell -match 'trim_working_set') { $d5 += 4.0 }
  elseif ($mem -match 'fn trim_working_set') { $d5 += 2.0 }
  if ($allSrc -match 'hibernate_inactive_tabs' -and $mem -match 'try_sleep_tab') { $d5 += 4.0 }
  if ($allSrc -match 'collect_processes' -and $uiAll -match 'Task Manager') { $d5 += 3.0 }

  # D6: Power-User Platform Pro (15 pts)
  if ($allSrc -match 'struct SavedSession' -and $uiAll -match 'SavedSession|RestoreNamedSession|SaveNamedSession') { $d6 += 3.0 }
  if ($allSrc -match 'struct ReadingItem' -and $uiAll -match 'AddReadingItem|Reading List') { $d6 += 3.0 }
  $cp = Get-Content src\ui\command_palette.rs -Raw
  if ($cp -match 'snap\.tabs' -and $cp -match 'snap\.bookmarks' -and $cp -match 'snap\.history' -and ($cp -match 'saved_sessions|reading_list')) {
    $d6 += 3.0
  } elseif ($cp -match 'snap\.tabs' -and $cp -match 'snap\.bookmarks') {
    $d6 += 1.5
  }
  $feat = Get-Content src\tabs\features.rs -Raw
  if ($feat -match '__gb_reader' -and $feat -match 'Sepia' -and $feat -match 'min read') { $d6 += 2.0 }
  elseif ($feat -match '__gb_reader') { $d6 += 1.0 }
  $us = Get-Content src\userscripts.rs -Raw
  if ($us -match '@run-at' -and ($us -match 'GM_addStyle' -or $allSrc -match 'GM_addStyle')) { $d6 += 2.0 }
  elseif ($us -match 'scripts_for_url') { $d6 += 1.0 }
  $dlUi = Get-Content src\ui\downloads.rs -Raw
  if ($dlUi -match 'RetryDownload' -and $dlUi -match 'VerifyDownloadHash') { $d6 += 2.0 }
  elseif ($dlUi -match 'CancelDownload') { $d6 += 0.5 }

  # D7: Security & Vault Hardening (10 pts)
  if (Test-Path src\vault\health.rs) { $d7 += 4.0 }
  $upd = Get-Content src\updater\install.rs -Raw
  if ($upd -match 'gbrowser-portable-x64\.exe' -and $allSrc -match 'verify::verify') { $d7 += 3.0 }
  if ($allSrc -match 'is_risky_file' -and $allSrc -match 'export_profile') { $d7 += 3.0 }

  # D8: Keyboard & UX Parity (5 pts)
  $keys = Get-Content src\ui\keys.rs -Raw
  $win = Get-Content src\webview_win.rs -Raw
  $fullKeys = ($keys -match 'Key::Comma' -and $win -match '0xBC') -and ($keys -match 'Key::S' -and $win -match '0x53') -and ($keys -match 'Key::R' -and $win -match '0x52') -and ($keys -match 'Key::Escape' -and $win -match '0x1B') -and ($keys -match 'AddReadingItem|Alt.*D' -and $win -match 'AddReadingItem|0x44')
  if ($fullKeys) { $d8 += 3.0 } else { $d8 += 1.5 }
  if ($allSrc -match 'RenameTabGroup' -and $allSrc -match 'CycleTabGroupColor') { $d8 += 1.0 }
  $readme = Get-Content README.md -Raw -Encoding UTF8
  $em = [char]0x2014
  if (-not $readme.Contains($em) -and -not $uiAll.Contains($em)) { $d8 += 1.0 }

  $total = [math]::Round($d1 + $d2 + $d3 + $d4 + $d5 + $d6 + $d7 + $d8, 2)
  Write-Output ("D1={0}/15 (passed={1}) D2={2}/10 D3={3}/15 (size={4}MB) D4={5}/15 (tp={6}) D5={7}/15 D6={8}/15 D7={9}/10 D8={10}/5" -f $d1,$passed,$d2,$d3,$mb,$d4,$tpCount,$d5,$d6,$d7,$d8)
  Write-Output ("TOTAL_SCORE=$total/100")
} finally {
  Pop-Location
}
