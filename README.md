<div align="center">
  <img src="assets/logo.svg" alt="GBrowser Logo" width="112" height="112" />
  <h1>GBrowser</h1>
  <p><strong>Lightweight, UI-friendly, privacy-focused desktop web browser written in Rust.</strong></p>

  <p>
    <a href="https://github.com/mhanafi09051998/gbrowser/releases/latest">
      <img src="https://img.shields.io/github/v/release/mhanafi09051998/gbrowser?style=flat-square&color=2563eb" alt="Latest Release" />
    </a>
    <a href="https://github.com/mhanafi09051998/gbrowser/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/mhanafi09051998/gbrowser/ci.yml?style=flat-square" alt="CI Status" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT License" />
    </a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20x64-0284c7?style=flat-square" alt="Windows 10/11 x64" />
    <img src="https://img.shields.io/badge/built%20with-Rust-ea580c?style=flat-square" alt="Built with Rust" />
  </p>

  <p>
    <a href="https://github.com/mhanafi09051998/gbrowser/releases/latest"><strong>Download Standalone Installer (Windows 10/11 .exe)</strong></a>
    &nbsp;&middot;&nbsp;
    <a href="#benchmark--browser-comparison">Benchmarks</a>
    &nbsp;&middot;&nbsp;
    <a href="#features">Features</a>
    &nbsp;&middot;&nbsp;
    <a href="#build-from-source">Build from Source</a>
  </p>
</div>

---

## Preview

<p align="center">
  <img src="assets/ui-preview.svg" alt="GBrowser v0.2.0 UI Preview" width="100%" />
</p>

## Download for Windows 10 / 11

Grab the ready-to-run Windows x64 binaries from [**GitHub Releases**](https://github.com/mhanafi09051998/gbrowser/releases/latest):

- **Standalone Installer (`GBrowser-Setup-0.2.0-x64.exe`, ~0.47 MB):** Guided Windows 10/11 setup wizard (per-user install, no admin password required), Start Menu & Desktop shortcuts, automatic WebView2 check, and clean Windows uninstaller.
- **Portable Executable (`gbrowser-portable-x64.exe`, ~0.89 MB):** Single standalone `.exe` — run directly without installation.

## Features

- **UI-Friendly Modern Interface:** Clean tab bar with site badges & loading spinners, crisp SVG toolbar icons, Back/Forward availability states, animated loading progress bar, and one-click **Light / Dark theme** switching synced with WebView2.
- **Welcoming New Tab & Speed Dial:** Live clock, greeting, centered search/URL bar, and 8 one-click Speed Dial shortcuts.
- **Multi-Tab Browsing:** Open, switch, middle-click close, double-click tab strip for new tab, and automatic new-tab handling for `target="_blank"` links.
- **Built-in Privacy Shields (Zero Extensions Needed):**
  - Network-level ad & tracker blocking on Windows (`ICoreWebView2::WebResourceRequested`) with a live blocked-request counter.
  - Automatic tracking query parameter stripping (`utm_*`, `fbclid`, `gclid`, `msclkid`, `mc_eid`, etc.).
  - **HTTPS-Only Mode:** Upgrades public `http://` navigations to `https://` automatically while exempting `localhost` and private LAN addresses.
  - Sends Global Privacy Control (`navigator.globalPrivacyControl = true`) and Do Not Track (`doNotTrack = "1"`).
- **Searchable Bookmarks & History:** Instant filter search inside slide-down drawers, persisted locally in `%APPDATA%\gbrowser\browser_state.json`.
- **Isolated Security Model:** Only the trusted toolbar WebView has a host IPC handler; web pages in content tabs never receive access to host IPC commands.

## Benchmark & Browser Comparison

<p align="center">
  <img src="assets/benchmark.svg" alt="GBrowser Benchmark Comparison" width="100%" />
</p>

| Metric / Capability | GBrowser v0.2.0 | Brave Browser | Mozilla Firefox | Microsoft Edge | Google Chrome |
| --- | --- | --- | --- | --- | --- |
| Standalone Offline Installer (Win x64) | **0.47 MB** | ~120 MB | ~65 MB | ~155 MB | ~115 MB |
| Installed App Footprint on Disk | **0.89 MB** | ~400 MB | ~250 MB | ~450 MB | ~380 MB |
| Host Shell RAM (Idle New Tab)* | **21.8 MB** | ~180–260 MB | ~190–280 MB | ~160–240 MB | ~180–280 MB |
| Built-in Ad & Tracker Blocker | Yes (Native) | Yes (Native) | Tracking only | Tracking only | Extension needed |
| Tracking URL Param Stripper | Yes (`utm_*`, `fbclid`, ...) | Yes | Yes (Strict) | No | No |
| Built-in HTTPS-Only Mode | Yes | Yes | Yes | Opt-in | Opt-in |
| Light & Dark Theme Toggle | Yes (1-click) | Yes | Yes | Yes | Yes |
| Telemetry / Account Sign-in Nag | **None (100% local)** | Minimal / Opt-out | Opt-out | Vendor telemetry | Vendor telemetry |
| Architecture | Rust (`tao` + `wry`) + Shared OS WebView2 | C++ / Bundled Chromium | C++ & Rust / Gecko | C++ / Bundled Chromium | C++ / Bundled Chromium |

> **Methodology & Transparency Note:** GBrowser v0.2.0 measurements (`0.47 MB` NSIS LZMA installer, `0.89 MB` release binary, `21.8 MB` host process working set) were measured directly on Windows 11 x64. GBrowser achieves a sub-1 MB footprint because it reuses the OS-shared Microsoft Edge WebView2 Runtime already present on Windows 10/11 (which runs its own renderer process when rendering web pages), whereas standalone browsers bundle an entire ~250–450 MB copy of Chromium or Gecko.

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` | Open new tab |
| `Ctrl+W` | Close active tab |
| `Ctrl+L` | Focus address bar |
| `Ctrl+R` / `F5` | Reload active tab |
| `Ctrl+D` | Toggle bookmark for current page |
| `Ctrl+B` | Toggle Bookmarks drawer |
| `Ctrl+H` | Toggle History drawer |
| `Alt+Left` / `Alt+Right` | Navigate Back / Forward |
| `Esc` | Close open drawer or cancel address bar edit |

## Architecture

```text
assets/
  logo.svg          Vector brand logo
  logo.png          512x512 transparent PNG emblem
  gbrowser.ico      Multi-resolution Windows icon (16, 32, 48, 64, 256 px)
  gbrowser.rc       Windows PE icon and VERSIONINFO resource
installer/
  gbrowser.nsi      NSIS 3 Modern UI standalone Windows 10/11 installer script
scripts/
  generate-icons.ps1   Reproducible icon asset generator
  build-installer.ps1  Builds release gbrowser.exe and GBrowser-Setup-x64.exe
src/
  main.rs           Window, event loop, tab lifecycle, theme sync, and layout
  omnibox.rs        URL resolution, DuckDuckGo search, HTTPS-only, param stripping
  privacy.rs        Curated ad/tracker blocklist and thread-safe privacy engine
  storage.rs        Local JSON persistence for bookmarks, history, settings, theme
  ui.rs             Trusted SVG toolbar chrome UI and Speed Dial New Tab page
  webview_win.rs    Windows WebView2 network request blocking and shortcut hooks
```

## Build from Source

### Prerequisites (Windows 10/11 x64)

- Rust stable toolchain (`x86_64-pc-windows-msvc`)
- Microsoft Edge WebView2 Runtime (preinstalled on Windows 11)
- Optional (for building the standalone `.exe` installer): NSIS 3 (`choco install nsis` or `winget install NSIS.NSIS`)

### Build & Run

```powershell
# Clone repository and enter project folder
git clone https://github.com/mhanafi09051998/gbrowser.git
cd gbrowser

# Run unit tests
cargo test

# Build optimized standalone executable (target\release\gbrowser.exe)
cargo build --release

# Launch
.\target\release\gbrowser.exe
```

### Build Windows 10/11 Standalone Installer

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
```

Outputs `dist\GBrowser-Setup-0.2.0-x64.exe` and `dist\gbrowser-portable-x64.exe`.

## License

Licensed under the [MIT License](LICENSE).
