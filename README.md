<p align="center"><img src="assets/logo.svg" alt="WinRustFork" width="140"></p>

<h1 align="center">WinRustFork</h1>

<p align="center"><b>Your Windows, minus the bloat — actively maintained fork of <a href="https://github.com/Lemxy/WinRust">WinRust</a>.</b><br>The taskbar, File Explorer, file search, Settings, and Task Manager rebuilt in native Rust.</p>

<p align="center">
  <a href="https://github.com/cute-johnny/WinRustFork/releases/latest"><img src="https://img.shields.io/github/v/release/cute-johnny/WinRustFork?style=for-the-badge&logo=github&label=release&color=B7410E" alt="Latest release"></a>
  <a href="https://github.com/cute-johnny/WinRustFork/releases"><img src="https://img.shields.io/github/downloads/cute-johnny/WinRustFork/total?style=for-the-badge&label=downloads&color=0078D4" alt="Downloads"></a>
  <a href="https://github.com/cute-johnny/WinRustFork/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/cute-johnny/WinRustFork/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=build" alt="Build"></a>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4?style=flat-square" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-6E5494?style=flat-square" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-555?style=flat-square" alt="License">
  <a href="https://github.com/cute-johnny/WinRustFork/stargazers"><img src="https://img.shields.io/github/stars/cute-johnny/WinRustFork?style=flat-square&logo=github&color=E3B341" alt="Stars"></a>
</p>

<p align="center">
  <a href="https://github.com/cute-johnny/WinRustFork/releases/latest"><b>⬇ Download WinRust.exe</b></a> ·
  <a href="#whats-different-in-this-fork">Fork highlights</a> ·
  <a href="#install">Install</a> ·
  <a href="#what-gets-installed">What's inside</a> ·
  <a href="#for-developers">Developers</a>
</p>

<p align="center">English | <a href="README.ru.md">Русский</a> | <a href="README.ja.md">日本語</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.zh.md">简体中文</a></p>

![The WinRust bar with its settings menu, Ruby theme](docs/screenshots/taskbar.webp)

> [!WARNING]
> **Read this first.** WinRust disables Windows Search, hides the stock taskbar, and can optionally replace `explorer.exe` as the shell. The installer is not code-signed, so Windows SmartScreen will warn you. A restore point is created before installation, and every change is reversible on uninstall, but test on a spare machine or VM first if you are unsure.

---

## Why WinRustFork

<table>
<tr>
<td width="33%" valign="top">⚡ <b>Fast</b><br>A folder window opens in ~60 ms instead of ~420 ms, and searching the entire <code>C:</code> drive takes ~45 ms (<a href="#benchmark">benchmarks</a>).</td>
<td width="33%" valign="top">🪶 <b>Light</b><br>The entire shell uses ~46 MB of RAM compared to ~366 MB for <code>explorer.exe</code>.</td>
<td width="33%" valign="top">🦀 <b>Native</b><br>Tiny Win32 Rust binaries — no .NET, no Electron, no WebView bloat.</td>
</tr>
<tr>
<td width="33%" valign="top">↩️ <b>Reversible</b><br>Original Windows settings and service states are backed up before install and restored in one click on uninstall.</td>
<td width="33%" valign="top">🎨 <b>Customizable</b><br>8 built-in styles (Normal, Ruby, Terminal, Floating dock, Tiling, White road, Win98, Win7), custom colors/opacity, any screen edge, 5 languages.</td>
<td width="33%" valign="top">🔐 <b>Signed auto-updates</b><br>Releases are built via GitHub Actions and verified against this fork's Ed25519 manifest signature.</td>
</tr>
</table>

## What's different in this fork

Built on top of upstream [Lemxy/WinRust](https://github.com/Lemxy/WinRust) `v0.8.0`, `WinRustFork` adds quality-of-life improvements and bug fixes:

- **Reliable maximized windows (`topbar`)**: Fixes windows accidentally un-maximizing on refresh, uses per-window DWM frame overhang (`DWMWA_EXTENDED_FRAME_BOUNDS`) so framed and custom-chrome windows fit cleanly on mixed-DPI setups, detects secondary-monitor work-area drift, and preserves maximized state across minimize/restore.
- **Win+V clipboard history**: Full keyboard navigation (arrow keys + Enter to paste) and image clipboard history.
- **Flicker-free Win+D without Explorer**: Minimizes/restores all windows at once while keeping z-order intact.
- **Instant multi-monitor previews & cycling**: Hovering an app button shows live previews immediately on every monitor; clicking an app with multiple windows cycles through them; tray menus stay open properly; pressing `Win` over fullscreen brings the bar.
- **`PrtSc` compatibility**: Leaves `PrtSc` alone when another screenshot tool (ShareX, Lightshot, etc.) has registered it.
- **Autostart without Explorer (`rs-shell`)**: Launches user autostart apps at logon when Explorer is not the shell.
- **Wi-Fi network list fix (`rust-settings`, `#279`)**: One-click desktop location permission toggle, setup switch, and saved-network fallback so Windows doesn't hide nearby Wi-Fi networks.
- **File Explorer (`rust-explorer`)**: Type a file path in the address bar to open it (configurable in Settings), resizable empty strip to the right of the file list, 85% default window scale, and mixed file/folder date sorting.
- **Task Manager (`rtaskmgr`)**: Reliably comes to the foreground when opened.
- **Fork updates & CI releases**: Auto-updater and GitHub Actions release pipeline point to `cute-johnny/WinRustFork` with signed `manifest.txt` / `manifest.sig`.

---

## Screenshots

| Run (`Win+R`) | File Manager (`rust-explorer`) |
|---|---|
| ![Run box with recent commands](docs/screenshots/run.webp) | ![rust-explorer, Ruby theme](docs/screenshots/explorer.webp) |

**Task Manager**

![Task Manager](docs/screenshots/task-manager.webp)

---

## Install

1. Download `WinRust.exe` from the [latest release](https://github.com/cute-johnny/WinRustFork/releases/latest) (Windows 10/11 x64).
2. Run it as administrator.
3. Choose **Express (recommended)** to install `rust-search`, `rtaskmgr-win32`, `topbar`, `rust-settings`, `wiztree`, and `photoview` while keeping `explorer.exe` intact — or choose **Custom (advanced)** to pick individual components including `rust-explorer` (replaces Explorer as the shell).

- **Try without installing**: Click **Try for 15 minutes without installing** on the first page to preview the bar, Start menu, and quick settings from a temporary folder without changing your system.
- **Stripped Windows / LTSC**: If Windows Search is already absent, that step is skipped with a warning instead of failing.
- **Per-user UAC handling**: If UAC prompts for a different admin account, startup entries, tasks, and profile tweaks still target the signed-in desktop user.
- **Automatic updates**: A `WinRust-update` scheduled task checks `cute-johnny/WinRustFork` at boot and daily, verifies `WinRust.exe` against the signed manifest (`manifest.txt` + `manifest.sig`), and updates only already-installed components. Logs live in `%ProgramData%\plugin-launcher\install.log`. Disable the scheduled task to opt out.
- **Manual updates**: Download the latest `WinRust.exe`, run as administrator, and click **Update**. Existing settings and backups are preserved.
- **Languages**: Switch between English, Русский, 日本語, Português (Brasil), 简体中文, and Español from the installer, **Bar settings → Language**, or `rust-settings` (stored in `%ProgramData%\WinRust\lang.txt`, applies live within a second).

## Remove

- Open `WinRust.exe` and click **Remove WinRust**, or use **Settings → Apps → Installed apps → WinRust → Uninstall**.
- Uninstall a single plugin via CLI: `plugin-launcher uninstall <plugin>`.
- **Recovery if no shell/taskbar is visible**: Press `Ctrl+Alt+Del` → Task Manager → Run new task → `explorer.exe`, then run **Remove WinRust**.

---

## What gets installed

| Plugin | What you get | What it changes in Windows |
|---|---|---|
| **rust-search** | Instant NTFS MFT file search (`Alt+Space` / `Win+S`), `Win+R` Run dialog with history & Tab completion (`Ctrl+Shift+Enter` for admin), inline calculator, `kill <name>`, and sandboxed community mods (`mods/README.md`). | Disables Windows Search service, blocks `SearchHost.exe`, hides taskbar search box. |
| **rtaskmgr-win32** | Fast native Task Manager (`Ctrl+Shift+Esc`), **Startup** boot-impact view, **What's slow** diagnostics (DPC/interrupts, hung windows, disk/boot), **Speed** opt-in reversible tweaks (Game/Work profiles, standby purge, Defender exclusions, NTFS tweaks, ad-block hosts, etc.), plus **rs-du** disk cleaner. | Redirects `taskmgr.exe` (system binary untouched). All Speed tweaks revert on uninstall. |
| **topbar** | Native taskbar with Start, tray, live previews on all monitors, `Win+V` clipboard history (text & images), `Win+D`, `Alt+Tab`, volume/network/calendar flyouts, and full theming/edge/auto-hide/dock options. Ships with **reshell** (hotkeys + taskbar watchdog) and **rs-du**. | Hides the stock taskbar; adds optional PowerShell profile aliases (`zoxide`, `rg`, `eza`, `bat` if installed). |
| **rust-explorer** | Tabbed file manager with desktop icon host, Recycle Bin/WSL/OneDrive/MTP phone support, multi-threaded SSD copier, built-in ZIP/7z archive browsing & compression, and address-bar file launch. | Replaces `explorer.exe` as the shell (auto-recovers if `topbar` exits); backs up and adjusts `InventorySvc`, `lfsvc`, `DoSvc`, and `svchost` threshold. Requires `topbar`. |
| **rust-settings** | Native Settings app (`Win+I`): Display (arrangement, resolution, refresh rate, night light), Sound (per-app volume/device), Power, Network/Wi-Fi/VPN/Hotspot, Bluetooth, Apps, Windows Update, Storage, Theme. | Installs binary and shortcut; opened by `Win+I` and bar menus. |
| **wiztree** | Disk-usage map ("WinRust Disk" in Start). | Binary and shortcut only. |
| **photoview** | Fast native image viewer. | Adds to "Open with" (does not override default). |
| **debloat** | Disables telemetry, Copilot, Recall, Start ads, background Edge. | Reversible services & registry policies. **CLI only:** `install debloat --yes`. |
| **purge** | Removes bundled inbox apps (Clipchamp, News, Weather, Xbox overlays, Teams, Cortana, Widgets, Skype, etc.) and telemetry tasks. | **IRREVERSIBLE.** Run `purge.exe` without flags first to preview. **CLI only:** `install purge --yes`. |

---

## Styles

Open **Bar settings → Theme** (gear icon on the bar) to switch styles live across `topbar`, `rust-explorer`, and `rust-search` (saved in `%ProgramData%\WinRust\style.txt`):

| Style | Look |
|---|---|
| **Normal** | Windows 11 blue, bottom bar |
| **Terminal** | Green on black, Consolas, square corners |
| **Floating dock** | Centered pill dock; maximized windows get the full screen |
| **Tiling** | Thin top bar, amber accent (`Ctrl+Alt+T` tiles open windows) |
| **White road** | Light ivory with subtle gold low-poly pattern |
| **Ruby** | Deep garnet with bright ruby gloss gradient |
| **Windows 98** *(Beta)* | Classic grey, navy accent, square corners, Tahoma |
| **Windows 7** *(Beta)* | Aero-like glass blue with white text |

---

## Benchmark

Single-machine measurements (Windows 11 IoT Enterprise 10.0.26300, RTX 4060 Laptop, NTFS) for order-of-magnitude comparison:

| Workload | Stock Windows | WinRust | Difference |
|---|---|---|---|
| Search all of `C:` (`rust-search` vs `dir /s`) | 8,340 ms | 45 ms | **185× faster** |
| Search all of `C:` (vs `Get-ChildItem -Recurse`) | 16,200–28,600 ms | 45 ms | **360–636× faster** |
| Open folder window (median of 5 runs) | 420 ms | 60 ms | **7× faster** |
| Shell RAM (`topbar` + `rust-explorer` + `rs-shell` + `reshell` vs `explorer.exe`) | 366 MB | 46 MB | **8× less RAM** |
| Copy 5,000 small files (~160 MB) | 16.3 s | 2.3 s | **7× faster** |
| ZIP 5,000 small files (`Compress-Archive` vs `rust-explorer`) | 48.4 s | 0.75 s | **64× faster** |
| Idle CPU (`topbar` vs `explorer.exe`) | 0.00–0.10% | 0.05–0.10% | On par |

---

## For developers

### Repository layout

```text
src/            Installer (plugin-launcher.exe): plugin registry, install/uninstall, CLI, UI, auto-updater
common/         Shared crate (winrust-common): i18n (t!/tf!), styles/palettes, MFT reader, eco/mem helpers
plugins/        Individual plugin crates (topbar, rust-explorer, rust-search, rtaskmgr-win32, rust-settings, ...)
ReShell/        Desktop hotkeys and topbar watchdog (ships with topbar)
tools/          winrust-sign (Ed25519 manifest signer for releases)
payload.txt     Binaries embedded into WinRust.exe
scripts/        Build, dev-update, benchmark, and release scripts
```

### Build & test

Requires Windows x64 and Rust stable (1.85+) with the MSVC toolchain:

```powershell
# Build all plugins, refresh payload/, and build target\release\plugin-launcher.exe
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1

# Run tests
cargo test --workspace
cargo test --manifest-path plugins\rust-search\Cargo.toml
```

| Script | Purpose |
|---|---|
| `scripts\build-all.ps1` | Full build: plugins → `payload\` → `plugin-launcher.exe` |
| `scripts\build-plugins.ps1` | Rebuild plugins into `payload\` without rebuilding the installer |
| `scripts\update-plugin.ps1 <plugin>` | Rebuild and hot-update a single installed plugin |
| `scripts\user-mode.ps1`, `scripts\dev-update.ps1` | Run shell plugins from `%LOCALAPPDATA%` on top of Explorer without admin |
| `scripts\fg-window.ps1` | Print what `topbar` sees for the active window (debugging fullscreen/maximize) |
| `scripts\release.ps1 vX.Y.Z` | Local signed release script (CI also builds & signs on `v*.*.*` tag push or manual dispatch via `.github/workflows/release.yml`) |

### Command line

From an **elevated** terminal:

```powershell
plugin-launcher list
plugin-launcher install <plugin>... --yes   # or `all` for Express components
plugin-launcher update <plugin>|all
plugin-launcher uninstall <plugin>
plugin-launcher rollback --yes              # remove everything
plugin-launcher try [minutes]               # 15-minute temporary preview
plugin-launcher autoupdate                  # run one update check immediately
```

### Issues & contributions

- **Bug reports & feature requests**: [Open an issue](https://github.com/cute-johnny/WinRustFork/issues/new) with your Windows version, installed plugins, and the end of `%ProgramData%\plugin-launcher\install.log` if installer-related.
- **Upstream project**: [Lemxy/WinRust](https://github.com/Lemxy/WinRust) · [Discord](https://discord.gg/5H4r7kBsxP)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
