# Mario Desktop Pet (Windows Shimeji in Pure Rust Win32)

[![Latest Release](https://img.shields.io/github/v/release/jaixmario/mario-pet?style=flat-square&label=download)](https://github.com/jaixmario/mario-pet/releases/latest)
[![GitHub Stars](https://img.shields.io/github/stars/jaixmario/mario-pet?style=flat-square)](https://github.com/jaixmario/mario-pet/stargazers)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?style=flat-square)](https://github.com/jaixmario/mario-pet/releases/latest)
[![Built With](https://img.shields.io/badge/Rust-Pure%20Win32%20(Zero%20Deps)-orange?style=flat-square)](Cargo.toml)
[![License: MIT](https://img.shields.io/github/license/jaixmario/mario-pet?style=flat-square)](LICENSE)

A fast, lightweight, open-source **Windows desktop pet / Shimeji companion** written in **pure native Win32 Rust** with **zero external crate or runtime dependencies** — no Java, no Electron, no WebView2, and no .NET required.

Mario patrols along the top edge of the Windows taskbar and open application or browser windows, jumps to bonk `?` coin and Super Star blocks, teleports between windows via green warp pipes, dances with floating `♪` notes, tosses bouncing fireballs, naps with `Zzz` bubbles, drops witty comic speech bubbles in **Hindi (Hinglish)** or **English**, and drops smoothly onto window top edges when dragged and released.

> **Like this project?** Give it a **Star** on GitHub to help others discover a lightweight, zero-bloat Windows desktop mascot!

---

## Download for Windows 10 & Windows 11

Grab prebuilt signed-off CI binaries from [**GitHub Releases**](https://github.com/jaixmario/mario-pet/releases/latest):

| File | Description |
| :--- | :--- |
| **`mario-setup.exe`** | Standalone Windows installer & uninstaller (choose **Show funny speech comments**, **Hindi (Default)** or **English**, startup toggle, Start Menu & Desktop shortcuts, Windows *Installed Apps* integration) |
| **`mario-widget.exe`** | Portable single-file executable — run directly with zero installation |

---

## Why Mario Desktop Pet?

| Feature | Mario Desktop Pet (Rust Win32) | Java Shimeji | Electron / WebView2 Pets |
| :--- | :--- | :--- | :--- |
| **External Runtime** | **None (0 dependencies)** | Java JRE required | Chromium / WebView2 (~150 MB+) |
| **Memory Usage (RAM)** | **`~1 MB` working set** | ~100–300 MB | ~150–400 MB |
| **Window-Edge Perching** | Native `DWMWA_EXTENDED_FRAME_BOUNDS` + Z-order visibility | Basic / uneven | Often broken or CPU-heavy |
| **Speech Comments** | **Hindi (Hinglish) & English** + app-aware reactions (optional) | None / static | Custom |
| **Native Installer** | Built-in pure Win32 `mario-setup.exe` + `uninstall.exe` | ZIP extract | Squirrel / NSIS |

---

## Highlights

- **Pure Win32 Native**: Direct FFI to `user32`, `gdi32`, `dwmapi`, `kernel32`, `advapi32`, and `shell32` — zero third-party Rust crates.
- **Restored Window Edge Perching**: Uses `EnumWindows` Z-order, `IsZoomed`, and `DWMWA_EXTENDED_FRAME_BOUNDS` so Mario only lands and warps onto visible non-maximized window top edges and the taskbar, rides along as you drag windows, and drops down if maximized, closed, or covered.
- **Funny Speech Comments (Hindi & English)**: Pops up click-through comic speech bubbles on actions (coins, Super Star power, dances, fireballs, warp pipes, naps), when grabbed and lifted (`"Chor mujhe!"` / `"Let me go!"`), and when you switch to VS Code, File Explorer, Terminal/PowerShell, Chrome/Edge/Brave/Firefox, YouTube, GitHub, ChatGPT/Claude, Spotify, Discord, Task Manager, Notepad, Calculator, and more. Defaults to **Hindi** on fresh setup, or choose **English** / turn comments **Off** during installation or anytime from the tray/right-click menu.
- **Bit-Packed Pixel Art**: 16×16 retro sprites (Mario frames, warp pipe, `?` block, Super Star, coin, fireball) compiled into **3 bits per pixel** (`128` bytes per frame in `[u64; 16]`) with 5 switchable palettes.
- **Per-Pixel Alpha Compositing**: Rendered via `UpdateLayeredWindow` into a transient 32-bit premultiplied ARGB DIB that is freed immediately after blitting.
- **Compact Registry State**: Preferences (comments toggle, Hindi/English language, costume, size, behavior, topmost, and persistent coin counter) pack into a single `u64` under `HKCU\Software\MarioPetWidget\Config`.

---

## Controls & Menu Options

- **Left-click**: Happy jump with `♥` emote + `+1` coin
- **Double-click**: Spawn and bonk a `?` block (coins or Super Star!)
- **Drag & drop**: Pick Mario up (he reacts with `"Chor mujhe!"` / `"Let me go!"`) and drop him onto any visible restored window titlebar/top edge or the taskbar
- **Right-click** (Mario or system tray icon):
  - **Actions**: Surprise Me!, Bonk `?` Coin Block, Star Power, Warp Pipe to Window / Taskbar, Happy Dance, Drop to Taskbar, Take a Nap
  - **Costumes**: Classic Mario, Dark Shadow Mario, Luigi (Emerald), Fire Mario, Gold Star Mario
  - **Sizes**: Small (`2x`), Medium (`3x`), Large (`4x`)
  - **Behaviors**: Patrol Taskbar, Stay & Chill, Follow Cursor
  - **Options**: Show Comments (`On`/`Off`), Comment Language (`Hindi (Hinglish)`, `English`), Always on Top, Show Mario, Launch at Windows Startup, Reset Coin Counter

---

## Building & Packaging from Source

Requires Rust (`x86_64-pc-windows-msvc` on Windows, or `x86_64-pc-windows-gnu` with `mingw-w64` for cross-compiling) and Windows SDK / MSVC linker:

```powershell
cargo test
cargo build --release
.\target\release\mario-widget.exe
```

To build the single-file standalone Windows installer (`mario-setup.exe`) with the embedded widget, startup registration, shortcuts, and built-in uninstaller (`uninstall.exe` + Windows *Installed Apps* integration):

```powershell
.\package.ps1
.\installer\target\release\mario-setup.exe
```

### Silent CLI Flags (`mario-setup.exe` / `uninstall.exe`)

By default the installer enables funny speech comments in **Hindi**. Override with CLI flags if scripting installs:

```powershell
# Default install (comments on, Hindi)
.\mario-setup.exe --install --dir "$env:LOCALAPPDATA\MarioPet" --quiet

# Install with English comments
.\mario-setup.exe --install --lang english --quiet

# Install with speech comments turned off
.\mario-setup.exe --install --no-comments --quiet

# Silent uninstall
.\uninstall.exe --uninstall --quiet
```

Supported flags: `--install`, `--uninstall`, `--quiet`, `--dir <PATH>`, `--comments`, `--no-comments`, `--lang <hindi|english>`, `--no-startup`, `--no-start-menu`, `--desktop-shortcut`, `--no-launch`, `--keep-settings`.

---

## Frequently Asked Questions (FAQ)

### How much RAM does Mario Desktop Pet use?
About **`~1 MB` working set** at rest (`~1.7 MB` private memory), because everything is pure Win32 FFI with transient DIB allocations and compile-time 3-bit packed sprites.

### Does it require Java, Electron, WebView2, or .NET?
No. Both `mario-widget.exe` and `mario-setup.exe` have **zero external dependencies** and run natively on Windows 10 and Windows 11.

### How do I turn off speech comments or switch between Hindi and English?
You can configure **Show funny speech comments** and choose **Hindi (Default)** or **English** directly in the `mario-setup.exe` installer, pass `--no-comments` / `--lang english` on CLI, or toggle **Show Comments** and **Comment Language** anytime by right-clicking Mario or the system tray icon. Reinstalling preserves your saved coins, costume, size, and behavior.

### Which apps trigger special comments?
Mario reacts to the active foreground window including **VS Code**, **File Explorer**, **Windows Terminal / PowerShell / CMD**, **Chrome / Edge / Brave / Firefox**, **YouTube**, **GitHub**, **ChatGPT / Claude / AI chats**, **Spotify / Music**, **Discord**, **Task Manager**, **Settings**, **Notepad**, **Calculator**, **Steam**, and code editors/IDEs.

---

## Project Layout

```text
.github/workflows/release.yml  Builds, tests, and publishes mario-setup.exe & mario-widget.exe
installer/                     Pure-native Win32 installer & uninstaller (mario-setup.exe)
src/
  main.rs      Window loop, drag/drop, tray icon, foreground tracker, and context menu
  comments.rs  Hindi (Hinglish) & English speech comments and foreground window classifier
  pet.rs       Physics, autonomous state machine, and bit-packed u64 settings
  render.rs    Premultiplied ARGB DIB compositor, click-through speech bubble, sprite scaling
  sprites.rs   Compile-time 3-bit pixel art sprites and 5 costume palettes
  surfaces.rs  Visible restored window edge detection and Z-order occlusion checks
  win32.rs     Minimal direct Win32 FFI bindings and structs
```

---

## License

Released under the [MIT License](LICENSE). Mario Desktop Pet is an unofficial fan-made open-source desktop widget for personal desktop customization.

