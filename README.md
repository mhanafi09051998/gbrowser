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
  <img src="assets/preview.png" alt="GBrowser home page (native Rust UI)" width="100%" />
</p>

## Download for Windows 10 / 11

Grab the ready-to-run Windows x64 binaries from [**GitHub Releases**](https://github.com/mhanafi09051998/gbrowser/releases/latest):

- **Standalone Installer (`GBrowser-Setup-1.0.0-x64.exe`):** Guided Windows 10/11 setup wizard (per-user install, no admin password required), Start Menu & Desktop shortcuts, Windows Default Browser registration, automatic WebView2 check, and clean uninstaller.
- **Portable Executable (`gbrowser-portable-x64.exe`):** Single standalone `.exe` to run directly without installation, with signed portable self-update support.

## Android

There is no Android build at the moment. The earlier PWA start page was removed because GBrowser is now 100% Rust (JavaScript is not allowed for its own UI); an Android client will return as a Rust/WebAssembly app.

## Features

- **100% Rust, native UI:** the toolbar, tabs, menu, side panels and the animated home page are drawn natively with egui (no HTML/CSS/JS for the browser itself). Web pages render in WebView2; the only JavaScript GBrowser ships is the small script injected into *web pages* (cosmetic ad hiding and a theme check), which WebView2 requires.
- **Modern interface:** tab bar with site badges & loading spinners, SVG icons, animated loading bar, and one-click **Light / Dark theme** that also re-themes pages that render their theme on the server (automatic reload when needed).
- **Interactive home page:** animated particle background that follows the pointer, live clock, greeting, search box and Speed Dial tiles with bundled brand logos.
- **Multi-Tab Browsing, Vertical Tabs, Workspaces & Split View:** Open, switch (`Ctrl+Tab`, `Ctrl+1..9`), pin, mute (`Ctrl+M`), duplicate, drag-reorder, group, move into color-coded isolated containers (`Personal`, `Work`, `Shopping`, `Banking`), view two tabs side by side with a draggable divider (`Ctrl+\`), organize spaces with an optional collapsible Vertical Tabs rail, reopen closed tabs (`Ctrl+Shift+T`), and restore sessions with lazy unloading and 30-second background checkpointing.
- **Unified Command Palette & Omnibox:** `Ctrl+K` / `Ctrl+Shift+P` searches open tabs, bookmarks, workspaces, and browser actions. Address bar supports selectable default search engines (`Google`, `DuckDuckGo`, `Startpage`, `Brave`, `Bing`) plus quick `!bangs` (`!g`, `!ddg`, `!yt`, `!gh`, `!w`, `!so`, `!maps`, `!r`).
- **Close Confirmation & Power Efficiency:** Asks before closing when open tabs or active downloads could be lost, and applies Windows EcoQoS (`ProcessPowerThrottling`) automatically when unfocused or minimized.
- **Built-in Privacy Shields, Element Picker & DoH:**
  - Network-level ad & tracker blocking on Windows (`ICoreWebView2::WebResourceRequested`) using Brave's `adblock` engine (EasyList, EasyPrivacy, uBlock filters, AdGuard, ABPindo, Peter Lowe, URLhaus, phishing lists) plus custom user filter rules, HTTPS custom list subscriptions, and an interactive page **Element Picker**.
  - Automatic tracking query parameter stripping (`utm_*`, `fbclid`, `gclid`, `msclkid`, `mc_eid`, etc.).
  - **HTTPS-Only Mode** and optional **DNS-over-HTTPS (DoH)**, custom Proxy override, WebRTC local-IP leak toggle, per-site **Force Dark Mode**, and per-site permission controls (`Camera`, `Microphone`, `Location`, `Notifications`, `Clipboard`).
- **Chrome-familiar layout:** sculpted tabs, circular nav buttons, pill omnibox, optional horizontal **Bookmarks Bar** (`Ctrl+Shift+B`), editable Speed Dial, **Site Info** security popup, **Task Manager** (`Shift+Esc`), **Reader Mode** (`Alt+R`), **Picture-in-Picture**, **Full-Page PNG Screenshot** (`Ctrl+Shift+S`), offline **QR Code** sharing, and a **right-hand side panel** (Shields / Bookmarks / History / Add-ons & UserScripts / Vault / Settings).
- **Profiles & Encrypted Backup (`.gbprofile`):** Run isolated profiles with `--profile=<name>` or create/launch them from Settings (`Ctrl+,`), and export/import bookmarks, rules, site exceptions, and UserScripts encrypted locally with AES-256-GCM + Argon2id.
- **Downloads & Fast Ranged Fetch:** Live Download Manager (`Ctrl+J`) with progress, speed, cancel/open/reveal controls, up to 16 parallel HTTP range connections (`fastdl`), risky file confirmation, and known-malware host blocking.
- **Bookmarks & Password Importer:** Import bookmarks directly from Chrome, Edge, or Brave profiles, import/export standard `bookmarks.html`, and import password CSV files into the encrypted Vault.
- **Signed Desktop & Portable Auto-Update:** Checks GitHub Releases in the background, verifies minisign signatures, and stages silent installer updates or self-swapping portable binary updates.
- **Memory saver & WebView2 tuning (default on):** a tab you leave is put to sleep immediately (memory trimmed, instant return) and discarded after 30 minutes (pinned tabs and media sites such as YouTube or Spotify stay awake). WebView2 keeps BackForwardCache enabled while disabling background networking, component updates, domain reliability, and crash reporting overhead.
- **Extensions (Chrome Web Store):** paste a Web Store link/ID or choose an unpacked folder in the Add-ons panel (Ctrl+Shift+E). Honest limits: WebView2 supports a *subset* of Chrome extension APIs (content-script extensions such as Dark Reader generally work); toolbar popups are not rendered; disabling or removing takes effect after a restart; private windows load no extensions.
- **Fast downloads:** large files from servers that support HTTP ranges are fetched with up to 16 parallel connections and merged into one file (the cap is deliberate: servers ban clients that open dozens of sockets). If the server resets many connections the downloader retries with 4 and then 1 connection; if that still fails the file is handed back to the normal WebView2 download. Cookie-protected or unsupported downloads use the normal WebView2 path. Risky file types (.exe, .msi, .ps1, ...) ask for confirmation; downloads from known malware hosts are blocked.
- **Signed desktop auto-update:** checks GitHub Releases every 2 hours in the background, downloads and verifies the minisign signature automatically, and offers one-click restart-to-update or silent installation when you close GBrowser.
- **Instant local omnibox suggestions:** typing in the address bar surfaces matching open tabs (`Switch to tab`), bookmarks, and history entries immediately. Google is the default search engine.
- **Searchable Bookmarks & History:** Instant filter search inside slide-down drawers, persisted locally in `%APPDATA%\gbrowser\browser_state.json`.
- **Isolated Security Model:** Only the trusted toolbar WebView has a host IPC handler; web pages in content tabs never receive access to host IPC commands.

## Benchmark & Browser Comparison

<p align="center">
  <img src="assets/benchmark.svg" alt="GBrowser Benchmark Comparison" width="100%" />
</p>

| Metric / Capability | GBrowser v0.3.1 | Brave | Firefox | Edge | Chrome |
| --- | --- | --- | --- | --- | --- |
| Installer size (Win x64)* | **1.7 MB** | ~120 MB | ~65 MB | ~155 MB | ~115 MB |
| Installed app size on disk* | **4.4 MB** | ~400 MB | ~250 MB | ~450 MB | ~380 MB |
| Built-in ad & tracker blocker | Yes (adblock engine) | Yes | Tracking only | Tracking only | Extension needed |
| Anti-fingerprinting | Yes | Yes | Yes (Strict) | Limited | No |
| Tracking URL param stripper | Yes | Yes | Yes (Strict) | No | No |
| HTTPS-only mode | Yes | Yes | Yes | Opt-in | Opt-in |
| Telemetry / sign-in nag | **None** | Minimal | Opt-out | Vendor | Vendor |
| Engine | Shared OS WebView2 (Chromium) | Bundled Chromium | Gecko | Chromium | Chromium |

\* Other browsers' sizes are approximate public figures and vary by version.

> **About memory (honest note):** GBrowser's own Rust process is small, but web pages are rendered by the Windows **WebView2 (Chromium)** runtime, so total RAM is in the same ballpark as other Chromium browsers: roughly **0.5 GB** with one idle New Tab page (measured on Windows 11, v0.3.1: browser + GPU + 3 renderers + network/storage services) and more with heavy sites such as YouTube/Gmail. GBrowser cannot make Chromium render pages with less memory; instead it reduces it with **Memory saver** (tab sleep/discard), efficiency-mode friendly tabs, and by blocking ad/tracker scripts that would otherwise be loaded.

## Vault (password manager)

Native egui panel (Ctrl+Shift+V), code in `src/vault/` and `src/ui/vault/`.

- Encrypted at rest with AES-256-GCM, key from your PIN via Argon2id (64 MiB, 4 passes). File: `%LOCALAPPDATA%\gbrowser\vault.bin` (+ one backup). Private windows never touch it.
- PIN (6+ chars, weak PINs rejected), 10 one-time recovery codes (shown once), brute-force delay that survives restarts, auto-lock (idle / minimise / exit).
- Built-in TOTP authenticator (RFC 6238), encrypted `.gbvault` export/import, password generator.
- Save prompt after an explicit form submit; autofill only after you click Fill, on an exact HTTPS (or localhost) origin match, never in iframes.
- Windows Hello is a convenience gate: it proves the signed-in user is present and then releases a DPAPI-protected key. It is not a hardware-bound key. The PIN always works.
- Limits: once filled, scripts of that same page can read the field; egui text fields may keep short-lived copies of typed secrets; screen-capture exclusion is best effort; an attacker with your files can attack the PIN offline (slowed by Argon2id) and can reset the local throttle file.

Cookies: Shields panel has "Block third-party cookies" (strips cookies from cross-site requests; does not stop cookies a third party sets), "Clear cookies when closing" (off by default) and "Delete cookies".

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` | Open new tab |
| `Ctrl+Shift+T` | Reopen last closed tab |
| `Ctrl+W` | Close active tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / Previous tab |
| `Ctrl+1..9` | Jump to tab 1..8 (9 = last tab) |
| `Ctrl+M` | Mute / Unmute active tab |
| `Ctrl+L` | Focus address bar |
| `Ctrl+R` / `F5` | Reload active tab |
| `F12` / `Ctrl+Shift+I` | Open Developer Tools |
| `Ctrl+D` | Toggle bookmark for current page |
| `Ctrl+B` | Toggle Bookmarks drawer |
| `Ctrl+H` | Toggle History drawer |
| `Alt+Left` / `Alt+Right` | Navigate Back / Forward |
| `Ctrl+N` / `Ctrl+Shift+N` | New window / New private window |
| `Ctrl+K` / `Ctrl+Shift+P` | Open Command Palette |
| `Ctrl+\` | Toggle Split View |
| `Ctrl+,` | Open Settings panel |
| `Ctrl+J` | Open Download Manager |
| `Ctrl+Shift+B` | Toggle Bookmarks Bar |
| `Ctrl+Shift+S` | Capture page PNG screenshot |
| `Alt+R` | Toggle Reader Mode |
| `Shift+Esc` | Open GBrowser Task Manager |
| `Ctrl+F` | Find in page |
| `Ctrl+P` | Print |
| `Ctrl+Shift+Del` | Delete browsing data |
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
  main.rs, app.rs, layout.rs, tabs.rs, events.rs   Window, event loop, tabs, layout
  omnibox.rs        URL resolution, Google search, HTTPS-only, param stripping
  privacy/          adblock engine, filter lists, cosmetic filtering, anti-fingerprint
  storage/          Atomic JSON persistence with multi-window merge
  updater/          GitHub Releases check + minisign-verified installer
  shell/, ui/       eframe/egui window, native chrome, sidebar, menu, home page (icons in assets/icons/)
  extensions/      Chrome Web Store (CRX) install, manifest checks, WebView2 profile calls
  fastdl.rs         Parallel ranged downloader
  memory.rs, webview_mem.rs   Memory saver (tab sleep / discard)
  webview_*.rs, menu_*.rs     WebView2 hooks, shields, menu actions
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

Outputs `dist\GBrowser-Setup-1.0.0-x64.exe` and `dist\gbrowser-portable-x64.exe`.

## License

Licensed under the [MIT License](LICENSE).
