---
name: update-info
description: >-
  Fetches the latest commits and tags from the two tracked upstream GTA 6 PC
  port forks (larp-more-better on git.gtahub.st and VODKA on GitHub) and
  summarizes what changed so the user can decide which improvements to port into
  Project Scarlett (which is based on larp-more-better). Activate when the user
  invokes /update_info or asks to check for upstream updates or new commits in
  the forks.
---

# Update Info (`/update_info`)

Tracks upstream commits and release tags across the two reference forks in `upstreams/`:
- **`larp-more-better`** (`https://git.gtahub.st/larp-more-better/larp-more-better.git`) — **base repository** for Project Scarlett (full source on Forgejo; note that experimental releases such as `v0.7.0-experimental` may be tagged ahead of `origin/main`).
- **`vodka`** (`https://github.com/skuza-oss/VODKA.git`) — secondary reference fork for performance, VRAM, rendering, stability, and launcher improvements.

Evaluates changes for **Project Scarlett**, keeping strict attention on **graphical fidelity preservation** (flagging any optimization that trades away image quality).

## Steps

1. **Fetch & list new commits and tags from both upstreams**
   Run the helper script in PowerShell (use `BypassSandbox: true` if network access is blocked in the sandbox):
   ```powershell
   powershell -ExecutionPolicy Bypass -File "d:\Projekty\Project Scarlett\.agents\skills\update-info\scripts\update_upstreams.ps1"
   ```
   - Optional flags:
     - `-NoPull`: fetch and compare without fast-forwarding local `HEAD`.
     - `-ShowRecent`: also print the last 5 commits for repositories that have no new commits.
     - `-ShowTagsAhead`: always list tags that point to commits not yet merged into the tracked branch (enabled by default).

2. **Inspect significant diffs**
   For every repository reporting `[NEW: ... commits]` or `[TAGS AHEAD OF <branch>]`, inspect the key commits/tags using:
   - `git -C "d:\Projekty\Project Scarlett\upstreams\<repo>" show <ref> --stat`
   - `git -C "d:\Projekty\Project Scarlett\upstreams\<repo>" show <ref>` (for rendering/performance/memory/upscaler/config changes)
   - For `larp-more-better` snapshot release tags ahead of `main`: compare `origin/main..<tag>` using `git diff --stat origin/main..<tag> -- ':!third-party/'`.

   Focus specifically on:
   - **Performance & frame-pacing / 1% lows** optimizations (threading, command lists, GPU sync, shader heap, allocator, PGO).
   - **VRAM / RAM management** & memory leak fixes (especially 8–10 GB cards, copy slabs, BLAS compaction, pager shrink).
   - **Rendering, shaders, upscalers** (DLSS / DLSS-RR / FSR / XeSS / DLSS 5 NR), **Reflex / Reflex 2 Frame Warp / Frame Generation**, **HDR**.
   - **Graphical fidelity check**: explicitly flag any change that gains FPS by degrading image quality (e.g., aggressive LOD/mip bias, reduced shadow/RT/texture/volumetric resolution, forced dynamic resolution scaling, lowered draw distance, shader shortcuts), because Project Scarlett prioritizes preserving visual fidelity.

3. **Present a structured report in Polish**
   Group findings by fork (`larp-more-better` first as Project Scarlett's base, then `vodka`) and categorize each notable change into:
   - **Warte wdrożenia (bez straty jakości)** — real engine/renderer optimizations, bugfixes, VRAM/stability fixes, useful features/presets.
   - **Uwaga na jakość obrazu (fidelity trade-off)** — FPS gains achieved by cutting visual quality.
   - **Pominięte / kosmetyczne** — CI, README, funding, refactoring without runtime impact.

   If a fork has 0 new commits on its tracked branch, note `[UP TO DATE]` with its latest commit hash/date **and** still report any tags ahead of the branch (e.g. `v0.7.0-experimental`). If a fork failed to fetch, report the exact error.

4. **Ask for next action**
   Ask the user which specific commits, tags, or features they want to analyze deeper or integrate into Project Scarlett.
