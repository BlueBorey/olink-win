# Olink for Windows 11 (Phase 1)

Lightweight Windows 11 port of [`whozdgt/Olink`](https://github.com/whozdgt/Olink) — an open-source, native Rust + Tauri v2 (WebView2) replacement for the official OPPO / OnePlus / realme **O+ Connect** desktop client.

## Why?

- **Memory footprint**: ~15 MB Working Set (~2.7 MB Private Memory) idle in tray vs. ~490 MB WS / ~1.78 GB Private Commit for the official Electron + Sunlogin + Node.js O+ Connect client.
- **No bloat**: Zero background remote-control daemons, zero bundled Node.js agents, zero telemetry.

## Phase 1 Status

- [x] QR-code pairing (`TCP 10152`, SCP v4 + UKey2 P-256 + EPI session crypto)
- [x] Bidirectional clipboard sync (`arboard` on Windows)
- [x] Bidirectional file & folder transfer (`oshare` / `pcsend` over TLS + `icdf`, native Windows file dialogs via `rfd`, downloads to `~/Downloads/Olink`)
- [x] Phone notifications & battery status (Windows Toast notifications via `winrt-toast-reborn`)
- [x] Single-instance lock & authenticated loopback TCP IPC (`%LOCALAPPDATA%\olink\run\ipc.addr`)
- [x] Pure-Rust `p256` + `ring` crypto backend (builds cleanly with LLVM-MinGW UCRT without requiring MSVC or CMake)
- [ ] Phase 2: Phone screen mirroring / WebRTC cast window via WebView2 (currently stubbed on Windows)

## Usage Notes

1. **Close official O+ Connect first**: Both Olink and official OPPO Connect bind `TCP 10152` (and `46888` for file transfer). Exit O+ Connect and stop its background service (`O+Connect Service` / `devicespace.exe`) before pairing.
2. Run `src-tauri\target\release\olink.exe`. Click the system tray icon to open the UI and scan the pairing QR code from your phone's **O+ Connect / 跨屏互联**.

## Building on Windows 11

### Option A: LLVM-MinGW UCRT (No Visual Studio required)

```powershell
# 1. Install LLVM-MinGW UCRT (e.g. via winget)
winget install MartinStorsjo.LLVM-MinGW.UCRT

# 2. Install the matching Rust toolchain
rustup toolchain install stable-x86_64-pc-windows-gnullvm --profile minimal

# 3. Run unit tests & build release binary
.\build-win.ps1
```

### Option B: MSVC

If you have Visual Studio Build Tools (`cl.exe`) installed, standard `cargo build --release` inside `src-tauri` works directly as well.
