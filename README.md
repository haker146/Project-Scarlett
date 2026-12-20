# Project Scarlett

**Project Scarlett** is a private Windows x64 compatibility and translation runtime fork tuned for **NVIDIA GeForce RTX 5070 (Blackwell, 12 GB GDDR7)** and **AMD Ryzen 7 5700X3D (Zen 3, 96 MB L3 3D V-Cache)**.

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## Lineage & Starting Commit

- **Start of Project Scarlett:** commit `4851977` (reset onto `larp-more-better v0.7.0-experimental` / `862f596`, engine `e6c0b95`, launcher `77da05a`, pure native SM 6.10 shader translation with zero bundled `.hlsl` replacements).
- **Upstream GPL-3.0 lineage:** built on `larp-frontier` (CuddlyBlanket) and `larp-more-better` under `GPL-3.0-or-later`. Full attribution and build lineage are preserved in [CREDITS.md](CREDITS.md) and [LICENSE](LICENSE).
- **Visual Parity First:** no shader downgrades, accuracy hacks, or `FAST_FP` shortcuts are introduced by default.

## Key Features

- **Pure native shader translation (SM 6.10):** no bundled replacement shader packs.
- **Zen 3 Fat-LTO engine build:** `[profile.release-znver3]` (`-C target-cpu=znver3`, Fat LTO, `codegen-units = 1`) packaged as `bin\scarlett-znver3.exe` and `bin\scarlett.exe`.
- **Desktop Launcher (`scarlett-launcher.exe`):** custom pure-Rust D3D12 UI (`Vice/Scarlett` neon glassmorphism theme) with 5 real-settings tabs (`Home`, `Graphics`, `Display & HDR`, `Controls & Audio`, `Tools`), live `SHA-256` verification, hardware health card, and DualSense HID detection.
- **Unified configuration (`scarlett.toml`):** automatically migrates an existing `lmb.toml` on first launch.
- **Official redistributables downloaded in CI (not committed to git):**
  - Microsoft DirectX 12 Agility SDK `1.620.2` → `bin\D3D12\`
  - NVIDIA DLSS `310.9.16` → `bin\dlss\`
  - NVIDIA Streamline SDK `2.14.16` → `bin\streamline\` (deduplicated with `bin\dlss\`)

## Target Hardware Baseline

| Component | Target Specification |
|---|---|
| **GPU** | NVIDIA GeForce RTX 5070 (Blackwell GB20x, 12 GB GDDR7, ~11.66 GiB dedicated) |
| **CPU** | AMD Ryzen 7 5700X3D (Zen 3, 8C / 16T, 96 MB L3 3D V-Cache) |
| **RAM** | 32 GB DDR4 |
| **Display** | 2560×1440 @ 120 Hz |

## Quick Start

1. Download the `Project-Scarlett-win64` artifact from GitHub Actions and extract it into a fresh folder.
2. Run `scarlett-launcher.exe`.
3. Choose your legally owned Xbox Series (GDK) title directory (`MicrosoftGame.config` or title executable).
4. Pick a profile (`Low-End PC`, `Series S`, `Series X`, `PS5 Pro`, or `High-End PC`) and press **Play**.
5. Press **F10** in-game for the Quick Side Panel, **F9** to cycle the performance HUD, and **Ctrl+F12** to write a privacy-scrubbed local bug report bundle.

## Building (GitHub Actions / Windows x64)

Builds run automatically on `windows-2025` via [`.github/workflows/build.yml`](.github/workflows/build.yml):

```powershell
# Engine (Zen 3 Fat-LTO)
$env:RUSTFLAGS = "-C target-cpu=znver3"
cargo build --profile release-znver3 --locked --target x86_64-pc-windows-msvc -p larp

# Desktop Launcher (pure Rust D3D12 UI)
Set-Location launcher
Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
cargo build --locked --release --target x86_64-pc-windows-msvc -p larp-launcher
```

## License & Credits

Licensed under `GPL-3.0-or-later` — see [LICENSE](LICENSE), [CREDITS.md](CREDITS.md), and the `.license.txt` notices bundled with downloaded runtimes.
