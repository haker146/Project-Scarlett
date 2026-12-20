# Project Scarlett — Master Implementation Plan & Handoff

> **Purpose:** Self-contained handoff document so a fresh conversation can immediately start implementing Phase 1 without re-scanning the entire repo.
> **Language rule:** Always communicate with the user in **Polish** (keep original English graphics/API/code terminology).
> **Auto-loaded rules:** `GEMINI.md` includes `.agents/rules/nvidia-gpu-opt.md` (Principal Graphics & Systems Engineer @ NVIDIA, *Visual Parity First*, code-only grounding).

---

## 1. Current State & Git Anchors (Verified)

- **Repo (PRIVATE):** `https://github.com/haker146/Project-Scarlett` (`main`)
- **Workspace root:** `d:\Projekty\Project Scarlett\`
- **Upstream mirrors** (gitignored under `upstreams/`, tracked via `/update-info` skill in `.agents/skills/update-info/`):
  - **Base:** `upstreams/larp-more-better` — `https://git.gtahub.st/larp-more-better/larp-more-better.git`
    - `main` = `af6892c` (docs on `v0.6.3`)
    - **Seeded from tag `v0.7.0-experimental` = `862f596`** (2026-12-18, engine `e6c0b95` / launcher `77da05a`, pure native translator SM 6.10, **0** hand-written `.hlsl` replacements).
  - **Reference fork:** `upstreams/vodka` — `https://github.com/skuza-oss/VODKA.git`
    - `main` = **`da4549a` (`v0.8.1`, 2026-12-19)** — source of selective CPU/VRAM/Reflex/bugfix ports (**do NOT port** its `110` `.hlsl` replacements or `FAST_FP` — violates *Visual Parity First*).
- **Project Scarlett git history:**
  - `4851977` — **Start of Project Scarlett** (full reset onto `larp-more-better v0.7.0-experimental` `862f596` + `[profile.release-znver3]` + Win64 CI).
  - `1d8e6b8` — `fix(build)`: added `strip_verbatim()` in `crates/larp-hle/build.rs:387-401` so `clang-cl` resolves `libopus` relative `#include "x86/vq_sse.h"` without Windows `\\?\` prefix.
  - `725e305` — `fix(ci,launcher)`: enforced `text eol=lf` in `.gitattributes` and `launcher/compat/v0.6/.gitattributes` for Ed25519-signed `index.sha256` & `*.json`, auto-emitted `bin/version.json` (UTF-8 no BOM, `v0.7.0-scarlett-<sha>`, `config_schema: 1`), and added CI `--inventory` verification gate.
- **No local Rust/MSVC toolchain installed** (`rustc`/`cargo`/`cl.exe`/`clang.exe` not on `PATH`). All builds run on **GitHub Actions (`windows-2025`)** via `.github/workflows/build.yml`.
- **Verified user target hardware** (from `larp-launcher.exe --inventory`):
  - **GPU:** `NVIDIA GeForce RTX 5070` (`blackwell` / GB20x, driver `621.14`, **`dedicated_mib: 11943` ≈ `11.66 GiB`**)
  - **CPU:** `AMD Ryzen 7 5700X3D` (Zen 3, 8C/16T, 96 MB L3 3D V-Cache)
  - **RAM / Pagefile:** `32693 MiB` DDR4 / `44981 MiB` commit limit
  - **Display:** `2560x1440 @ 120 Hz` (`hdr_capable: false`)
  - **Install test folder:** `C:\ProjectScarlett\`
- **Local assets in workspace root:**
  - `Jason_Lucia_Lock_And_Load_landscape.jpg` (`1.89 MB`) — hero artwork for Home tab (repo is **private**, approved to embed in `launcher/assets/hero.jpg`).
  - `PS5 PRO PRESET (UPDATED).ini` — older `2026-12-14` In-game export (differs from `packaging/frontier-launcher/bin/presets/launcher/PS5 Pro.ini` in 11 keys; both still force `upscaler = dlss-rr`, `rr_mode = default`→`balanced`, `rr_preset = default`→Model F, `rt_directional_shadows = low`).
  - `VODKA vs larp-more-better.pdf` (gitignored).

---

## 2. Confirmed User Decisions (All Approved)

1. **Full rebrand `LMB` / `larp-more-better` / `LARP_*` → `Project Scarlett` / `SCARLETT_*`:**
   - User wants **no `larp` branding left anywhere**, including env vars (`LARP_*` → `SCARLETT_*`).
   - **Measured scope (exact counts):**
     - `LMB` / `larp-more-better` / `lmb.toml`: `327` hits in `launcher/`, `127` hits in `crates/` + `apps/`, **`0`** hits in `crates/larp-shader/`.
     - `LARP_*` env vars: **`342`** hits in `launcher/`, **`5,099`** hits in `crates/larp-gpu/`, `crates/larp-hle/`, `apps/larp/`, **`254`** hits in `crates/larp-shader/`.
   - **Cache impact discipline:**
     - **Sub-phase 1A (`Cache: NONE`):** Rebrand `README.md` (note Project Scarlett starts at commit `4851977`; preserve GPL-3.0 lineage in `CREDITS.md` / `LICENSE`), `launcher/`, `lmb.toml` → `scarlett.toml` (with one-time auto-migration from existing `lmb.toml`), PE metadata (`launcher/apps/larp-launcher/build.rs`), window titles, UI strings, `LMB_LAUNCHER_PARENT` → `SCARLETT_LAUNCHER_PARENT`, binary names (`scarlett-launcher.exe`, `scarlett-znver3.exe`, `scarlett.exe`), and **outside `crates/larp-shader/`** migrate `LARP_*` → `SCARLETT_*` (recommended: staged helper or scripted rename verified by CI `cargo build` + `--inventory`).
     - **Sub-phase 1B (`Cache: FULL`, batch with Phase 5):** Rename remaining `254` `LARP_*` references inside `crates/larp-shader/` (and `crates/larp-gpu/src/shader_cache.rs` + crate names if desired) so the user's current compiled shader cache isn't invalidated early.
   - **Trap to handle carefully:** `launcher/compat/v0.6/*.json` + `index.sha256` are **Ed25519-signed** (`index.sig` + `fixture.pub`). **Do NOT edit those files in place** without either regenerating the signing keypair or bypassing the legacy v0.6 Ed25519 check for v0.7 installs in `launcher/crates/larp-settings/src/legacy.rs:load_for`.
   - Keep `upstreams/` untouched (gitignored) so `/update-info` keeps working.
2. **Hero artwork:** Embed `Jason_Lucia_Lock_And_Load_landscape.jpg` directly in `launcher/assets/hero.jpg` (`include_bytes!`, since repo is private).
3. **UI controls:** **Real engine settings ONLY** — zero mockup placeholders (no fake *Path Tracing* toggle, no fake controller latency number; real `SHA-256` hash of the engine exe, real `is_dualsense_hid` status from `launcher/apps/larp-launcher/src/discover.rs`, real `scarlett.toml` fields).
4. **CI Auto-download of official redistributable runtimes in `.github/workflows/build.yml`:**
   - **Zero `.dll` committed to git!** Download unmodified official packages during CI packaging (with GitHub Actions cache + Authenticode verification + `.license.txt` files + `SHA256SUMS.txt` entries):
     1. **`bin\D3D12\`** (`D3D12Core.dll`, `d3d12SDKLayers.dll`) — **Microsoft DirectX 12 Agility SDK `1.620.2`** (`https://www.nuget.org/packages/Microsoft.Direct3D.D3D12`)
     2. **`bin\dlss\`** (`nvngx_dlss.dll`, `nvngx_dlssd.dll`, `nvngx_dlssg.dll`) — **NVIDIA DLSS `310.9.16`** (`https://github.com/NVIDIA/DLSS`)
     3. **`bin\streamline\`** (`sl.interposer.dll`, `sl.common.dll`, `sl.dlss_g.dll`, `sl.pcl.dll`, `sl.reflex.dll`) — **NVIDIA Streamline SDK `2.14.16`** (`https://github.com/NVIDIA-RTX/Streamline`)
   - **Deduplicate** `nvngx_dlss.dll` / `nvngx_dlssg.dll` (place only in `bin\dlss\`; `launcher/apps/larp-launcher/src/nvidia.rs:50-65` already searches both `bin/dlss` and `bin/streamline`, saving ~66.5 MB).

---

## 3. Launcher Redesign Spec (Pure Rust D3D12 + `larp-ui`)

- **Renderer:** Custom immediate/retained D3D12 UI (`launcher/apps/larp-launcher/src/gui/paint.rs`, `rows.rs`, `window.rs`, `launcher/crates/larp-ui/src/`). Already supports custom hero images, blur/glassmorphism, gradients, rounded borders, and `Inter` font.
- **Visual identity:** Dark Vice/Scarlett glassmorphism, neon pink (`#ff5da2` / `#ff75b6`) → coral/orange (`#ff9184` / `#ffc573`) active gradients, subtle neon borders, clean `#100e20` / `#201c33` surfaces, green `#2ee59d` verified badges.
- **New App Icon (`VI/S` neon):** Replace the procedural 32×32 generator in `launcher/apps/larp-launcher/build.rs:60-100` with a crisp multi-resolution `launcher/assets/scarlett.ico` (`16/24/32/48/64/128/256 px`): dark rounded square, glowing purple→pink→orange border, stylized `VI` filled with Vice sunset palms + neon pink script `S`. Also embed as top-left navbar logo.
- **Custom Titlebar + Top Navbar (shared across all 5 tabs):**
  - Left: `VI/S` icon + **`PROJECT SCARLETT`** (`GTA VI UTILITY FORK`).
  - Center: pill tabs **`Home` | `Graphics` | `Display & HDR` | `Controls & Audio` | `Tools`** (active tab: pink→orange gradient pill).
  - Right: green version/hash badge (`v0.7.0 · Hash Verified`), user pill (real Windows username), custom `─ □ ×` window controls in `window.rs`.
- **5 Screens (based on user mockups):**
  1. **`Home`:** Full-bleed embedded `hero.jpg` (`Jason_Lucia_Lock_And_Load_landscape.jpg`) with left + bottom gradient vignette (keeping Jason & Lucia unobstructed), gradient `PROJECT SCARLETT` title, `HASH VERIFIED` badge (real SHA-256 of `bin/scarlett.exe`), glowing `▶ PLAY` button, `Change Game` / `Add to Steam` / `Launcher Settings` buttons, right-side glassmorphic **`SYSTEM HEALTH`** card (NVIDIA driver, Commit limit, Build Hash, D3D12 / Frame Gen readiness), bottom 5 **`PERFORMANCE PROFILES`** cards with vector icons (`Low-End PC`, `Series S`, `Series X` gold `RECOMMENDED` border, `PS5 Pro`, `High-End PC`).
  2. **`Graphics`:** 2-column layout — left: rounded cards (`CORE`, `VISUALS & ADD-ONS`, `ADVANCED RAY TRACING`) with pink→orange toggles, gradient sliders, segmented pills (only real `scarlett.toml` settings!); right: **`SETTINGS OVERVIEW`** card describing the selected option + footer `Changes save automatically · Config: scarlett.toml` + `Undo`.
  3. **`Display & HDR`:** 2-column layout — left: monitor, resolution, window mode, frame pacing, frame cap, VSync, tearing, HDR controls; right: procedural **`HDR Calibration Preview`** (peak nits / Rec.2020 scale).
  4. **`Controls & Audio`:** 2-column layout — left: button prompts (Auto/PS/Xbox), KBM preset, mixed input, DualSense haptics & adaptive triggers, audio output; right: **`INPUT DEVICE STATUS`** with vector DualSense outline + real `is_dualsense_hid` connected state.
  5. **`Tools`:** 3-column grid of rounded utility cards (`Shader Cache`, `Save Manager`, `Snapshots`, `Overlay & UI`, `Add to Steam`, `Desktop Shortcut`, `NVIDIA Shader Heap`, `Bug Report`, `Open Logs Folder`, `Open scarlett.toml`, `Developer Overrides`) + bottom toggles (`Include latest save in bug reports`, `Close Steam when starting game`).
- **Verification:** Run `scarlett-launcher.exe --gui-smoke <dir>` (existing mode in `gui/smoke.rs`) + `--inventory` in CI to verify rendering and manifest recognition.

---

## 4. Empirical Findings from Live Testing (RTX 5070 12 GB)

- **Screenshot test on `PS5 Pro` preset (`2560x1440`, `Streamline 2x paused`):**
  - `30 FPS | 33.5 ms | 1% low 22 FPS | CPU 32.9 ms | VRAM 10.5 / 11.2 GB (94%!)`
  - Flickering/blurred shadows & bloom glow appeared with **`DLSS RR` (`dlss-rr`)**.
  - Switching to **`DLSS SR`** **immediately reduced VRAM and restored clean shadows/sharpness**.
- **Root causes verified in code:**
  1. `crates/larp-hle/src/settings/lmb_config.rs:1933-1937` maps `rr_mode = default` → **`balanced` (`58%` of 1440p ≈ 835p)**; `dlss.rs:1258-1264` defaults to RR Model F; `rr_rt_blend = auto` strips stock denoisers (`by_hash.rs:292-360`); `PS5 Pro.ini:111` sets `rt_directional_shadows = low`.
  2. **Idle SR retention trap (`crates/larp-gpu/src/dlss.rs:1638-1755`):** `SR_IDLE_GRACE_FRAMES = [180, 600, 1800]` (6 s / 20 s / 60 s at 30 FPS) and `SR_FLIPS_TO_PIN = 3` pins `SR` **permanently** alongside `RR` in VRAM! By contrast, `VODKA v0.8.1` (`upstreams/vodka/crates/larp-gpu/src/dlss.rs:1656-1675`) uses `keep_sr_room(budget, used) = budget >= 10 GiB && (budget - used) >= 1 GiB` and releases idle `SR` after **3 seconds** (at `10.5 / 11.2 GB`, free = `0.7 GB < 1 GiB`!).
  3. **12 GB VRAM threshold gap:**
     - `crates/larp-gpu/src/cardmem.rs:191,1513`: `TIGHT_BUDGET = 10 GiB`, `SHARE_UNDER = 10 GiB`.
     - `crates/larp-gpu/src/pager.rs:254,423-427`: `EIGHT_GB_VRAM_MAX = 8.5 GiB`, `STREAM_POOL_MIN_VRAM = 14 GiB`.
     - RTX 5070 (`11.66 GiB` dedicated / `11.2 GB` DXGI) falls **between `10 GiB` and `14 GiB`**.
  4. **Harmless CI warnings (15 `#[warn(dead_code)]` from LMB `v0.7.0-exp`):** `draw.rs:2424`, `pipeline/host.rs:886`, `pipeline/cs_canon.rs:26,30-33,245,796`, `pipeline/samplers.rs:171,179`, `apps/larp/src/heap_events/view_guard.rs:104,111,112,333`. Silence cleanly with targeted `#[cfg(test)]` / `#[allow(dead_code)]` during Phase 1 (do **not** delete test-used items).

---

## 5. Master Roadmap (Phases 0 → 6)

| Phase | Cache | Tasks |
|---|---|---|
| **0** ✅ | `NONE` | Seed `862f596`, `[profile.release-znver3]` (Fat-LTO), Win64 CI, `clang-cl` verbatim fix (`1d8e6b8`), LF Ed25519 + `bin/version.json` + `--inventory` gate (`725e305`). |
| **1A** *(Next)* | `NONE` | • Generate multi-res **`VI/S` `scarlett.ico`** (256→16 px) + copy hero jpg → `launcher/assets/hero.jpg`.<br>• Clean `README.md` (document start commit `4851977`; preserve GPL-3.0 credits in `CREDITS.md`/`LICENSE`).<br>• Rebrand `LMB` → `Project Scarlett`, `lmb.toml` → `scarlett.toml` (with auto-migration), PE metadata, binary names (`scarlett-launcher.exe`, `scarlett-znver3.exe`, `scarlett.exe`), `LMB_LAUNCHER_PARENT` → `SCARLETT_LAUNCHER_PARENT`, `build.yml`.<br>• Staged `LARP_*` → `SCARLETT_*` migration outside `crates/larp-shader/`.<br>• Update `.github/workflows/build.yml` to auto-download **Agility SDK `1.620.2` + DLSS `310.9.16` + Streamline `2.14.16`** (cached, deduplicated, `.license.txt` kept, Authenticode checked, `SHA256SUMS.txt`).<br>• Redesign all 5 launcher tabs (`Home`, `Graphics`, `Display & HDR`, `Controls & Audio`, `Tools` + custom titlebar).<br>• Silence the 15 `dead_code` warnings cleanly.<br>• Fix sticky `SETTINGS_OPEN_ACTIVE` latch in `native_settings/preview.rs` trapping Streamline DLSS-G in `status=paused_menu` (+ transition logging in `sync_menu_fg_pause()`). |
| **2** | `NONE` | **CPU / 3D V-Cache (`5700X3D`) & Visual Parity** — port from `VODKA v0.8.1`: async logger (`crates/larp-core/src/logging.rs`, keep sync opt-in), `COMPUTE` command allocator (`crates/larp-gpu/src/allocators.rs:33`), `safecopy.rs` 256B unrolled AVX2 + `prefetcht0`, audit/port mirror filter weights **`#3543`** (`apps/larp/src/subrender.rs`), hot-path `be442fa` (lockless descriptor teardown), `b867175` (shadow scratch reuse w/o SipHash), `a389ba2` (1024-shard `texture_layout`). *(Do NOT re-port Opus, BCPack, libdeflate, or `untile_sw4kb` — Scarlett already has AVX2/native equivalents!)* |
| **3** | `NONE` | **`VRAM/PCIe` for RTX 5070 (12 GB GDDR7)** — port `keep_sr_room` from `VODKA` `dlss.rs` (`< 1 GiB` free DXGI releases idle `SR` under `RR` in 3 s, no permanent pin); close the `10..14 GiB` gap in `cardmem.rs` / `pager.rs` (soft budget ~`10.2–10.6 GiB` + per-pool telemetry); port `c21b51c` (4 KiB pager slot protection), `613d1d9` (`Format 26` alias-pool), `a39824e` (per-slice mip masks), `3377e4e`/`7971c01` (mip-0 detile + direct plain-file reads); compare `untile_sw4kb.rs` coverage vs `VODKA` `detile_gpu.rs`. |
| **4** | `NONE` | **`RTAS`, `Reflex` & `Async Compute`** — port `rt/prebuild.rs` (include SM 6.10 `ALLOW_DATA_ACCESS` in hash key!); **A/B test `RTAS`**: `LMB` (`TLAS FAST_BUILD + BLAS FAST_TRACE`, ~1.47× larger BLAS) vs `VODKA` (`TLAS FAST_TRACE + BLAS stock`); adapt `CpuSleep::Auto` (`reflex.rs` hysteresis `88/96%` GPU busy) onto Scarlett's `slfg.rs`/`skodar.rs`/`pacing.rs`; Blackwell `Async Compute` overlap audit (Nsight/PIX); A/B `LARP_DLSS_RR_PRESET=d|e` vs `f` and `rt_directional_shadows`. |
| **5 (+1B)** | `FULL` | **Shader / Blackwell (single cache rebuild)** — audit `xbanks` in `crates/larp-shader/src/emit/lower.rs`; register pressure / `Warp32` occupancy audit for 64 native ray-query shaders (algebraic opts in `emit/bitcode/opt.rs`, **zero `FAST_FP`**); finish renaming remaining `254` `LARP_*` env vars inside `crates/larp-shader/` + `shader_cache.rs`. |
| **6** | `FULL` | **Blackwell GB20x R&D (absent in both forks)** — **SER** (`HitObject` / `ReorderThread`), **Opacity Micromaps (OMM)** on 4th-gen RT cores, **DirectStorage `GDeflate`**, **CLAS / Mega Geometry**. |

---

## 6. Benchmarking Tools Available

- **CapFrameX** (installed by user): primary independent A/B tool for avg / `1%` / `0.1%` lows and frametime variance.
- **Built-in:** `tools/frame-report/frame_report.py` (parses `play.log` UTC windows to CSV/JSON), `LARP_CARD_TIMES=1`, `LARP_CARD_CLOCK=1`, `LARP_MINI_PIX_DUMP`, `zip-logs`.

---

## 7. Quick Start Prompt for the Next Conversation

> Read `@docs/SCARLETT_PLAN.md` and start executing **Phase 1A** step by step (generate `VI/S` neon icon `launcher/assets/scarlett.ico`, embed `Jason_Lucia_Lock_And_Load_landscape.jpg` as `launcher/assets/hero.jpg`, clean `README.md`, rebrand `LMB`/`lmb.toml` → `Project Scarlett`/`scarlett.toml` with migration, redesign all 5 launcher tabs in `gui/paint.rs`/`rows.rs`/`window.rs`, add auto-download of Agility SDK `1.620.2` + DLSS `310.9.16` + Streamline `2.14.16` in `.github/workflows/build.yml`, and silence the 15 `dead_code` warnings). Push once ready for GitHub Actions verification.
