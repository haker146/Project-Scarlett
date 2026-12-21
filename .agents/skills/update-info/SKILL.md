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

3. **Update the Scarlett Dashboard Inbox (`docs/status.json` + `docs/SCARLETT_DASHBOARD.html`)**
   For every notable new feature, optimization, or bugfix discovered in either fork (skip pure CI/README/funding noise unless relevant), add it to the **`Inbox (do oceny)`** bucket (`status: "triage"`) so nothing gets lost between chats — never assign directly to an active Sprint until the user approves it!
   - Prepare a temporary JSON array (e.g. inside the scratch directory, **not** the repo root) with objects containing:
     - `id`: stable unique slug (e.g. `lmb082-<slug>` or `vodka090-<slug>`).
     - `title`: short readable Polish/English title.
     - `what`: 1–2 plain Polish sentences explaining what it does for the player.
     - `detail`: exact commit/tag, touched files, and key technical notes (in Polish with English API/file names).
     - `priority`: `P0` / `P1` / `P2` / `P3` (for **RTX 5070 12 GB + Ryzen 7 5700X3D**).
     - `category`: `Wydajność` / `Obraz / RT` / `VRAM / Pamięć` / `Stabilność` / `Interfejs` / `Funkcjonalność` / `Infrastruktura`.
     - `cache`: `NONE` / `FULL` / `MIXED`.
     - `source`: e.g. `LMB v0.8.2` or `VODKA v0.9.0-rc.4`.
     - `upstream_ref`: exact deduplication anchor (e.g. `LMB abc1234` or `VODKA v0.9.0-rc.4:<file>`).
     - `fidelity`: `"ok"` or `"tradeoff"` (set `"tradeoff"` if the change trades away visual quality — shown as `⚠ Trade-off obrazu` on the dashboard!).
     - `conflict`: optional short string if Project Scarlett already has an equivalent or custom implementation in that file/area (triggers the Plusy/Minusy comparison protocol from `.agents/rules/nvidia-gpu-opt.md`).
   - Run the sync script (it validates schema, deduplicates by `id`/`upstream_ref`, updates `docs/status.json`, and keeps `<script id="scarlett-status-data">` in `docs/SCARLETT_DASHBOARD.html` strictly identical):
     ```powershell
     python "d:\Projekty\Project Scarlett\.agents\skills\update-info\scripts\sync_dashboard.py" --add "<temp_items.json>" --set-lmb "<hash (tag)>" --set-vodka-main "<hash (tag)>" --set-vodka-tags <tag1> <tag2>
     ```
   - Omit `--set-*` flags for upstreams that did not move. If there are no notable new items, run `--check` to verify parity only.

4. **Present a structured report in Polish**
   Group findings by fork (`larp-more-better` first as Project Scarlett's base, then `vodka`) and categorize each notable change into:
   - **Warte wdrożenia (bez straty jakości)** — real engine/renderer optimizations, bugfixes, VRAM/stability fixes, useful features/presets.
   - **Kolizja z naszym kodem (`⚔`)** — apply the *Plusy / Minusy / Ryzyko / Cache impact* comparison protocol from `.agents/rules/nvidia-gpu-opt.md` with a clear recommendation (*Zostawić nasze* / *Przejąć upstream* / *Połączyć*).
   - **Uwaga na jakość obrazu (fidelity trade-off)** — FPS gains achieved by cutting visual quality.
   - **Pominięte / kosmetyczne** — CI, README, funding, refactoring without runtime impact (not added to Inbox).

   If a fork has 0 new commits on its tracked branch, note `[UP TO DATE]` with its latest commit hash/date **and** still report any tags ahead of the branch (e.g. `v0.9.0-rc.4`). If a fork failed to fetch, report the exact error.

5. **Ask for triage decision**
   List how many new items landed in **`Inbox (do oceny)`** and ask the user which ones to:
   - promote into a specific Sprint (`Sprint 1/2/3`, `status: "planned"`),
   - park in `Backlog VODKA` / `Backlog / R&D`, or
   - mark as `skipped` (`Pominięte`).
   Never auto-commit or push changes.
