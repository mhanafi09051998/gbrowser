# GBrowser

GBrowser is a lightweight, privacy-focused desktop web browser written in Rust using `tao` and `wry` (WebView2 on Windows). It compiles to a single standalone executable (`gbrowser.exe`) with no Node.js or external frontend build toolchain required.

## Features

- **Multi-tab browsing:** Open, switch, and close tabs; `target="_blank"` links open automatically in a new tab.
- **Omnibox navigation:** Direct URL navigation, local dev host support (`localhost:3000`, `127.0.0.1`), and DuckDuckGo search fallback.
- **Built-in privacy shields:**
  - Network-level ad & tracker request blocking on Windows (WebView2 `WebResourceRequested`) plus navigation blocking and live blocked-request counter.
  - Tracking query parameter stripping (`utm_*`, `fbclid`, `gclid`, `msclkid`, `mc_eid`, etc.).
  - HTTPS-Only mode (automatically upgrades public `http://` URLs to `https://`, while exempting `localhost` and private LAN addresses).
  - Global Privacy Control (`navigator.globalPrivacyControl = true`) and Do Not Track (`doNotTrack = "1"`).
- **Local Bookmarks & History:** Persisted locally in your OS config directory (`%APPDATA%\gbrowser\browser_state.json` on Windows).
- **Keyboard Shortcuts:**
  - `Ctrl+T` — New tab
  - `Ctrl+W` — Close active tab
  - `Ctrl+L` — Focus address bar
  - `Ctrl+R` / `F5` — Reload active tab
  - `Ctrl+D` — Toggle bookmark for current page
  - `Ctrl+B` — Toggle Bookmarks panel
  - `Ctrl+H` — Toggle History panel
  - `Alt+Left` / `Alt+Right` — Back / Forward

## Architecture

```text
src/
  main.rs         Window, event loop, tab lifecycle, and layout orchestration
  omnibox.rs      URL resolution, search fallback, HTTPS-only upgrade, tracker param stripping
  privacy.rs      Curated ad/tracker blocklist and thread-safe privacy state
  storage.rs      Local JSON persistence for bookmarks, history, and privacy settings
  ui.rs           Trusted toolbar chrome UI and offline New Tab start page
  webview_win.rs  Windows WebView2 network request blocking and native shortcut hooks
```

Only the trusted toolbar WebView has an IPC handler (`window.ipc`). Content tabs never expose host IPC commands to web pages.

## Prerequisites (Windows)

- Windows 10/11 x64 with Microsoft Edge WebView2 Runtime (preinstalled on Windows 11)
- Rust stable toolchain (`x86_64-pc-windows-msvc`)

## Build & Run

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

## License

Licensed under the [MIT License](LICENSE).
