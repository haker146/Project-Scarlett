---
name: update-info
description: >-
  Fetches the latest commits from all tracked upstream GTA 6 PC port forks
  (larp-more-better, vodka, tequila, victory-bogdy, kelvaroq) and summarizes
  what changed so the user can decide which improvements to port into Project
  Scarlett. Activate when the user invokes /update_info or asks to check for
  upstream updates or new commits in the forks.
---

# Update Info (`/update_info`)

Tracks upstream commits across all reference forks in `upstreams/` and evaluates changes for **Project Scarlett**, keeping strict attention on **graphical fidelity preservation** (flagging any optimization that trades away image quality).

## Steps

1. **Fetch & list new commits from all upstreams**
   Run the helper script in PowerShell (use `BypassSandbox: true` if network access is blocked in the sandbox):
   ```powershell
   powershell -ExecutionPolicy Bypass -File "d:\Projekty\Project Scarlett\.agents\skills\update-info\scripts\update_upstreams.ps1"
   ```
   - Optional flags:
     - `-NoPull`: fetch and compare without fast-forwarding local `HEAD`.
     - `-ShowRecent`: also print the last 5 commits for repositories that have no new commits.

2. **Inspect significant diffs**
   For every repository reporting `[NEW: ... commits]`, inspect the key commits using:
   - `git -C "d:\Projekty\Project Scarlett\upstreams\<repo>" show <hash> --stat`
   - `git -C "d:\Projekty\Project Scarlett\upstreams\<repo>" show <hash>` (for rendering/performance/memory/upscaler/config changes)

   Focus specifically on:
   - **Performance & frame-pacing / 1% lows** optimizations (threading, command lists, GPU sync, shader heap, allocator).
   - **VRAM / RAM management** & memory leak fixes.
   - **Rendering, shaders, upscalers** (DLSS / DLSS-RR / FSR / XeSS), **Reflex / Reflex 2 / Frame Generation**, **HDR**.
   - **Graphical fidelity check**: explicitly flag any change that gains FPS by degrading image quality (e.g., aggressive LOD/mip bias, reduced shadow/RT/texture/volumetric resolution, forced dynamic resolution scaling, lowered draw distance), because Project Scarlett prioritizes preserving visual fidelity.

3. **Present a structured report in Polish**
   Group findings by fork and categorize each notable change into:
   - **Warte wdrożenia (bez straty jakości)** — real engine/renderer optimizations, bugfixes, VRAM/stability fixes, useful features/presets.
   - **Uwaga na jakość obrazu (fidelity trade-off)** — FPS gains achieved by cutting visual quality.
   - **Pominięte / kosmetyczne** — CI, README, refactoring without runtime impact.

   If a fork has 0 new commits, note `[UP TO DATE]` with its latest commit hash/date. If a fork failed to fetch, report the exact error.

4. **Ask for next action**
   Ask the user which specific commits or features they want to analyze deeper or integrate into Project Scarlett.
