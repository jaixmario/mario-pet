# Mario Desktop Pet

A lightweight, pure-native Windows desktop companion written in Rust with zero external crate dependencies.

Mario patrols along the top edge of the Windows taskbar, jumps to bonk `?` coin and Super Star blocks, teleports across the screen through green warp pipes, dances with floating `♪` notes, tosses bouncing fireballs, naps with `Zzz` bubbles, chases your cursor if asked, and drops smoothly back down when picked up and tossed.

## Highlights

- **Pure Win32**: Direct FFI to `user32`, `gdi32`, `kernel32`, `advapi32`, and `shell32` — no WebView2, Direct3D, or external crates.
- **Bit-packed pixel art**: 16×16 sprites (Mario frames, warp pipe, `?` block, star, coin, fireball) are packed at compile time at **3 bits per pixel** (`128` bytes per frame in `[u64; 16]`).
- **Per-pixel alpha**: Rendered via `UpdateLayeredWindow` into a transient 32-bit premultiplied ARGB DIB that is freed immediately after blitting.
- **Compact state**: Preferences and the persistent coin counter fit inside a single `u64` stored in `HKCU\Software\MarioPetWidget`.
- **Tiny footprint**: ~125 KB release binary, `~1 MB` working set at rest (`~1.6 MB` private memory).

## Controls

- **Click**: Happy jump with `♥` emote + `+1` coin
- **Double-click**: Spawn and bonk a `?` block (coins or Super Star!)
- **Drag & drop**: Pick Mario up and drop him back onto the taskbar
- **Right-click** (Mario or tray icon):
  - **Actions**: Surprise Me!, Bonk `?` Coin Block, Star Power, Warp Pipe Teleport, Happy Dance, Take a Nap
  - **Costumes**: Classic Mario, Dark Shadow Mario, Luigi (Emerald), Fire Mario, Gold Star Mario
  - **Sizes**: Small (`2x`), Medium (`3x`), Large (`4x`)
  - **Behaviors**: Patrol Taskbar, Stay & Chill, Follow Cursor
  - **Options**: Always on Top, Launch at Windows Startup, Reset Coin Counter

## Building

Requires Rust (`x86_64-pc-windows-msvc`) and the Windows SDK / MSVC linker:

```powershell
cargo test
cargo build --release
.\target\release\mario-widget.exe
```

## Project Layout

```text
src/
  main.rs     Window loop, drag/drop, tray icon, and context menu
  pet.rs      Physics, autonomous state machine, and packed settings
  render.rs   Premultiplied ARGB DIB compositor and sprite scaling
  sprites.rs  Compile-time 3-bit pixel sprites and costume palettes
  win32.rs    Minimal Win32 FFI bindings and structs
```
