# Mario Desktop Pet

A lightweight, pure-native Windows desktop companion written in Rust with zero external crate dependencies.

Mario patrols along the top edge of the Windows taskbar and open application/browser windows, jumps to bonk `?` coin and Super Star blocks, teleports between the taskbar and open windows via green warp pipes, dances with floating `♪` notes, tosses bouncing fireballs, naps with `Zzz` bubbles, chases your cursor if asked, and drops smoothly onto window top edges or the taskbar when dragged and released.

## Highlights

- **Pure Win32**: Direct FFI to `user32`, `gdi32`, `dwmapi`, `kernel32`, `advapi32`, and `shell32` — no WebView2, Direct3D, or external crates.
- **Restored Window Edge Perching**: Uses `EnumWindows` Z-order, `IsZoomed`, and `DWMWA_EXTENDED_FRAME_BOUNDS` so Mario only lands and warps onto visible non-maximized (restored) window top edges and the taskbar, rides along if you move the window, and drops down if maximized, closed, or covered.
- **Funny Hindi Comments**: Pops up witty Hinglish comic speech bubbles on actions (coins, star power, dances, fireballs, pipes, naps), when grabbed and lifted (`"Chor mujhe!"`), and when you open apps like VS Code, File Explorer, Terminal, Browser/YouTube, Task Manager, and more.
- **Bit-packed pixel art**: 16×16 sprites (Mario frames, warp pipe, `?` block, star, coin, fireball) are packed at compile time at **3 bits per pixel** (`128` bytes per frame in `[u64; 16]`).
- **Per-pixel alpha**: Rendered via `UpdateLayeredWindow` into a transient 32-bit premultiplied ARGB DIB that is freed immediately after blitting.
- **Compact state**: Preferences and the persistent coin counter fit inside a single `u64` stored in `HKCU\Software\MarioPetWidget`.
- **Tiny footprint**: ~130 KB release binary, `~1 MB` working set at rest (`~1.7 MB` private memory).

## Controls

- **Click**: Happy jump with `♥` emote + `+1` coin
- **Double-click**: Spawn and bonk a `?` block (coins or Super Star!)
- **Drag & drop**: Grab Mario (watch him yell `"Chor mujhe!"`) and drop him onto the top edge of any open window/tab or back onto the taskbar
- **Right-click** (Mario or tray icon):
  - **Actions**: Surprise Me!, Bonk `?` Coin Block, Star Power, Warp Pipe to Window / Taskbar, Happy Dance, Drop to Taskbar, Take a Nap
  - **Costumes**: Classic Mario, Dark Shadow Mario, Luigi (Emerald), Fire Mario, Gold Star Mario
  - **Sizes**: Small (`2x`), Medium (`3x`), Large (`4x`)
  - **Behaviors**: Patrol Taskbar, Stay & Chill, Follow Cursor
  - **Options**: Funny Hindi Comments, Always on Top, Show Mario, Launch at Windows Startup, Reset Coin Counter

## Building & Packaging

Requires Rust (`x86_64-pc-windows-msvc`) and the Windows SDK / MSVC linker:

```powershell
cargo test
cargo build --release
.\target\release\mario-widget.exe
```

To build the single-file standalone Windows installer (`mario-setup.exe`) with the embedded widget, startup registration, shortcuts, and built-in uninstaller (`uninstall.exe` / Windows Installed Apps integration):

```powershell
.\package.ps1
.\installer\target\release\mario-setup.exe
```

Silent CLI flags are also supported:

```powershell
.\mario-setup.exe --install --dir "$env:LOCALAPPDATA\MarioPet" --quiet
.\uninstall.exe --uninstall --quiet
```

## Project Layout

```text
.github/workflows/release.yml  Builds and publishes mario-setup.exe on v* tags or manual dispatch
installer/                     Pure-native Win32 installer & uninstaller (mario-setup.exe)
src/
  main.rs      Window loop, drag/drop, tray icon, and context menu
  comments.rs  Funny Hindi/Hinglish comments and foreground app classifier
  pet.rs       Physics, autonomous state machine, and packed settings
  render.rs    Premultiplied ARGB DIB compositor, speech bubble renderer, and sprite scaling
  sprites.rs   Compile-time 3-bit pixel sprites and costume palettes
  surfaces.rs  Visible window edge detection and Z-order occlusion checks
  win32.rs     Minimal Win32 FFI bindings and structs
```
