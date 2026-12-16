# Project Scarlett

Optimized Windows x64 compatibility & translation runtime + modern desktop launcher based on **larp-more-better (`v0.6.0`)**, built for **high graphical fidelity**, **rock-solid frame pacing (native 1440p DLSS Quality @ 30 FPS lock without Frame Generation)**, and **NVIDIA Reflex 2 Frame Warp**.

## Structure

- `engine/` — Rust compatibility runtime (`larp-core`, `larp-gpu`, `larp-hle`, `larp-shader`, `larp-pipeline`, `apps/larp`) seeded from `larp-more-better` `v0.6.0` (GPL-3.0-or-later).
- `launcher/` — Modern Tauri 2 + React + Vite + Tailwind CSS desktop launcher with Hero artwork banner, profile switching, live VRAM fit estimator, `.ini` import/export, and Reflex 2 / Fidelity controls.
- `presets/` — Reference `.ini` hardware & visual presets (including `PS5 Pro (Updated).ini`, `PS5 Pro.ini`, `XSX.ini`, `High End PC.ini`, `Series S.ini`).
- `scripts/` — Setup & maintenance helpers (`setup-toolchain.ps1`).
- `upstreams/` — Ignored local mirrors of reference upstream forks (`larp-more-better`, `vodka`, `tequila`, `kelvaroq`) tracked via `/update_info`.

## Prerequisites (Windows x64)

Run the toolchain checker:
```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\setup-toolchain.ps1"
```
To install missing Rust (`1.98.1`), Visual Studio 2022 C++ Build Tools, and LLVM automatically via `winget`:
```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\setup-toolchain.ps1" -Install
```

## Building

### Launcher (Frontend preview)
```powershell
cd launcher
npm install
npm run dev
```
*(Drop a custom GTA 6 wallpaper at `launcher/public/hero.jpg` to display it in the Hero banner.)*

### Launcher (Full Tauri desktop app, once Rust + MSVC are installed)
```powershell
cd launcher
npm run tauri build
```

### Engine (`scarlett` / `larp`)
```powershell
cd engine
cargo build --release --bin larp
```
