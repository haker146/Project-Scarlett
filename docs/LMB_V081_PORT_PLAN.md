# Project Scarlett — Plan Migracji i Wdrożenia `larp-more-better v0.8.1`

> **Cel:** Samowystarczalny dokument handoff do otwarcia w **nowym czacie**, żeby przenieść najlepsze zmiany z `larp-more-better v0.8.0 / v0.8.1` (`82a3657`, 2026-12-21) do **Project Scarlett** bez utraty żadnej naszej poprawki i bez zbędnego zużycia tokenów.
> **Język komunikacji:** Polski (oryginalne nazwy API, plików, flag i pojęć GPU po angielsku).
> **Zasada git:** **NIE** commituj ani nie wypychaj automatycznie — czekaj na wyraźne polecenie użytkownika.
> **Źródło danych statusu:** [docs/status.json](status.json) (lekki JSON dla LLM) + [docs/SCARLETT_DASHBOARD.html](SCARLETT_DASHBOARD.html) (interaktywny widok dla człowieka).

---

## 1. Punkt wyjścia (Zweryfikowane kotwice git & sprzęt)

- **Repo:** `https://github.com/haker146/Project-Scarlett` (`main`, prywatne)
- **Ostatni wypchnięty commit:** `09f4356` (`v0.7.0-scarlett-09f4356`, CI `50686071081` **SUCCESS**)
- **Bazowy snapshot LMB, z którego startował Scarlett:** `862f596` (`v0.7.0-experimental`, 2026-12-18)
- **Nowy upstream LMB w `upstreams/larp-more-better`:**
  - `v0.8.0` (`b72e757`, 2026-12-20, engine `4f79012`, launcher `f2d40e6`)
  - **`v0.8.1`** (`82a3657`, 2026-12-21, engine `ec5b73a`, launcher `258ed19`)
- **Reference fork `upstreams/vodka`:** `origin/main` = `da4549a` (`v0.8.1`), tagi przed mainem: `v0.9.0-rc.2`, `rc.3`, `rc.4` (2026-12-21 — **osobna analiza później**, nie mieszać z tym etapem).
- **Brak lokalnego `rustc` / `cargo` / MSVC:** cała kompilacja i testy idą na GitHub Actions (`windows-2025`, ~12–15 min). Dlatego przed każdym pushem trzeba dokładnie weryfikować sygnatury, importy i `windows = "0.62.2"`!
- **Docelowy sprzęt użytkownika:**
  - **GPU:** NVIDIA GeForce **RTX 5070** (`Blackwell` / `GB20x` / **`sm_120`**, sterownik `621.14`, `11943 MiB` ≈ `11.66 GiB`, DXGI budget `~10.5–11.2 GiB`)
  - **CPU:** AMD **Ryzen 7 5700X3D** (`Zen 3`, 8C/16T, 96 MB L3 3D V-Cache)
  - **RAM:** `32 GB DDR4-3200`, monitor `2560×1440 @ 120 Hz`, Windows 11 Build `26300`, HAGS On
- **Lokalne niezacommitowane zmiany (już gotowe w working tree — ZACHOWAĆ!):**
  - `crates/larp-gpu/src/progress.rs` — blokuje nadpisywanie `"window_ready"` przez późniejsze `prewarm` / `loading_cache` (+ test)
  - `launcher/apps/larp-launcher/src/gui/paint.rs` — po `window_ready` pokazuje zielony ekran **`Game is running` / `Active session` / `100%`** + przycisk **`Stop game`**
- **Niecommitowane pliki w root (ZOSTAWIĆ nietknięte):** `Jason_Lucia_Lock_And_Load_landscape.jpg`, `PS5 PRO PRESET (UPDATED).ini`
- **Permanenta ikona lokalna użytkownika (poza repo):** `C:\Users\Patryk\AppData\Local\ProjectScarlett\game.ico` przez `SCARLETT_GAME_ICON` (`AGENTS.md` §1 — **nie** commitować logo `®`).
- **Save użytkownika:** `C:\Users\Patryk\Downloads\Project-Scarlett-win64\data\7952987A\storage` (aktualizacja = podmiana tylko `bin\` + `scarlett-launcher.exe`, **nigdy** `data\` ani `scarlett.toml`).

---

## 2. Zmiany Project Scarlett, których NIE wolno zgubić podczas portu

| Plik | Nasza poprawka | Stan w LMB `v0.8.1` | Akcja przy porcie |
|---|---|---|---|
| `crates/larp-gpu/src/cardmem.rs` | `TIGHT_BUDGET` & `SHARE_UNDER` = **`12 GiB`** + teksty `"12 GB"` | Nadal `10 << 30` (`10 GiB`) | **ZACHOWAĆ** `12 GiB` |
| `crates/larp-gpu/src/dlss.rs` | `keep_sr_room` (VODKA: zwalnia idle `SR` po 3 s przy `< 1 GiB` free DXGI) | Nadal `[180, 600, 1800]` | **ZACHOWAĆ** `keep_sr_room` |
| `crates/larp-gpu/src/pager.rs` | Luka `10..14 GiB` (`5120 MiB` stream cap) + **VODKA `c21b51c`** (`resting_small` / `written_slots` `4 KiB`) | **Brak** `c21b51c` | **ZACHOWAĆ** oba |
| `crates/larp-gpu/src/cardmem/trim.rs` | `load.map_or(was, ...)` (`99 → 0` flapów `0/0 MB`) + `card_keep = 1` w `Warm` (`heaps_128m_released 111 → 92`) | Nadal `load.map_or(Tier::Calm, ...)` | **POŁĄCZYĆ**: nasze + LMB exponential backoff |
| `crates/larp-gpu/src/texture.rs` | `alias_writes` WAR+RAW Enhanced Barriers w `LAYOUT_COMMON` (`613d1d9`) | — | **ZACHOWAĆ** |
| `crates/larp-gpu/src/progress.rs` | Blokada regresji `window_ready` → `prewarm` (lokalnie!) | **Brak** | **ZACHOWAĆ** |
| `apps/larp/build.rs` + `crates/larp-gpu/src/host.rs` | `game.ico` / `SCARLETT_GAME_ICON` + fallback `VI/S` (ID 1) | **Brak** | **ZACHOWAĆ** |
| `apps/larp/src/advisor.rs` + `nvprofile.rs` | Auto-set `2048 MiB` (gdy elevated) + realna nazwa `scarlett-znver3.exe` | Rozbudowany `nv_heap.rs` | **POŁĄCZYĆ** |
| `launcher/` (całe UI) | Obsidian-plum glassmorphism, ikony wektorowe, hero art, skalowanie **`2.5×`**, Win11 HAGS fix, `Game is running` (lokalnie!) | Inny layout | **ZACHOWAĆ** nasz UI; przenosić tylko backendowe ficzery |
| `crates/larp-gpu/src/slfg.rs` | Diagnostyka `focused` / `futile_rearms` dla `eff_mult=1 status=ok` | — | **ZACHOWAĆ** |

---

## 3. Baseline wydajności (z CapFrameX + `play.log.err`, misja pościgu Lucii)

| Metryka | `e003460` (`224917`) | `09f4356` (`232725`) | Wniosek dla portu `v0.8.1` |
|---|---|---|---|
| **Sterta shaderów NVIDIA** | `512 MiB` | **`2048 MiB`** ✅ | Gotowe |
| **`vram trim` flapy `0/0 MB`** | `99` | **`0`** ✅ | Nie zgubić! |
| **`heaps_128m_released`** | `111` | **`92`** ✅ | Dołożyć LMB backoff |
| **`pso_wait_ms_sum`** | `193.4 ms` | **`23.2 ms`** ✅ | Zdrowe |
| **VRAM w użyciu** | `9133 / 10600 MB` | **`8832 / 10559 MB`** ✅ | `~1.73 GiB` zapasu |
| **Pościg `LAST 90s` Real FPS** | `25.03` (`39.96 ms`) | `25.04` (`39.93 ms`) | Cel #1: **`list/thin.rs` + `async_blas.rs`** |
| **Pościg `CpuActive` / `GpuActive`** | `39.79 / 22.35 ms` | `39.76 / 22.66 ms` | CPU **1.78×** wolniejsze od GPU! |
| **Ruch `RTAS`** | `54.5k` build / `761k` upd | `42.4k` build / `632k` upd | Cel #1: **`rt/async_blas.rs`** |
| **`PcLatency` p50 / p99** | `102.2 / 162.9 ms` | `104.7 / 163.2 ms` | Sprawdzić `CPU_BYPASS=1` |
| **Pikselizacja na wyspie (`final_play.log.err`)** | — | **`88×` `RR → SR` fallback** | `slot=0 (albedo) pooled=true layout=UNDEFINED` |
| **Large Pages** | `0 MiB` (`privilege_unavailable`) | `0 MiB` | Cel: **built-in Large Pages setup z LMB!** |

---

## 4. Plan wdrożenia krok po kroku (2 czyste etapy!)

### ETAP A — Pakiet **`Cache: NONE`** (zero rekompilacji shaderów, od razu pod CPU, ostrość i stabilność!)

1. **Ostrość obrazu i brak zbędnych kopii (`sampler.rs`, `pipeline/samplers.rs`, `sharpen.rs`, `mips.rs`):**
   - `crates/larp-gpu/src/sampler.rs` + `pipeline/samplers.rs`:
     - Domyślna krzywa `auto` mip LOD bias = **`AutoCurve::Nvidia`** (`nyquist`/`soft` jako opt-in).
     - `AF 16×` domyślnie włączone (`is_none_or`), z ochroną **`point_1x`** i **`reduction == 0`** (nie psuje shadow/comparison/point samplerów!).
   - `crates/larp-gpu/src/sharpen.rs`:
     - **Direct NGX output** do wejścia passu `CAS`/`NIS` (eliminuje kopię całego `1440p` co klatkę; fallback na kopię gdy NGX odmówi) + prewarm w tle (`larp-sharpen-prewarm`).
     - Domyślny filtr: **`CAS`** (FidelityFX Contrast Adaptive Sharpening).
   - `crates/larp-gpu/src/mips.rs`:
     - Port `VODKA #4020`: pełny nieprzesunięty odczyt 2D zastępuje brakujące/odrzucone mipy (`Textures stuck blurry` / `12 GB+ textures recover`) + keep max 1 warm block dla `<= 1 MiB` (duże bloki zwalniane).

2. **CPU / Draw-Calls / RTAS (największy realny skok bazowych FPS na `5700X3D`!):**
   - `crates/larp-gpu/src/list/thin.rs` + integracja w `list.rs` (`SCARLETT_DEFER_LISTS=1|auto`, domyślnie OFF do A/B):
     - Lock-free bounded MPMC ring (`ChunkPool`), `min(4, max(2, cores/4))` wątków tłumaczących na 16T CPU — celuje prosto w **`CpuActive 39.8 ms` / `7842 draws/frame`**.
   - `crates/larp-gpu/src/rt/async_blas.rs` + `rt.rs` (`SCARLETT_RT_DROP_UNBUILT`):
     - Asynchroniczne budowanie BLAS — celuje w **`42k–54k rt_builds` i `631k–761k rt_updates`**.
   - `launcher/apps/larp-launcher/src/large_pages.rs` (built-in **Large Pages setup**):
     - Aktywacja `SeLockMemoryPrivilege` dla **`2445 MiB`** pamięci gry → mniej TLB missów na Zen 3 / `5700X3D`.

3. **Stabilność VRAM, `RR ↔ SR` i UX:**
   - `crates/larp-gpu/src/cardmem/trim.rs`:
     - Dołożyć LMB exponential backoff (`EMPTY_HEAP_BASE_COOLDOWN_TICKS = 4..120`, 1 s → 30 s) **do** naszego fixa `load.map_or(was, ...)` i `card_keep = 1`.
   - **Fix `88× RR ↔ SR` z `LMB v0.8.1` (`dlss.rs`, `poolheap.rs`, `host.rs`, `gbuffer.rs`):**
     - `crates/larp-gpu/src/dlss.rs:485` (`rr_capable()`) + `crates/larp-gpu/src/poolheap.rs:820-852` (`is_rr_guide_target()`, `exempt_from_pool()`): wyłącza cele G-bufferu `0..=2` ze współdzielonej sterty `alias_pool` (`pooled == false`), dzięki czemu `keeps_guide_layout()` utrzymuje layout zamiast zrzucać `slot=0 (albedo)` do `UNDEFINED` (działa też przy przełączeniu `SR → RR` w locie).
     - `crates/larp-gpu/src/host.rs:17925` + `crates/larp-gpu/src/dlss.rs:4228` (`guide_layout_of_now()`): śledzi `recorded_layout0()` między niewysłanymi listami komend (List A → List B), nadal odrzucając cel przy jawnym `DISCARD`.
     - `crates/larp-gpu/src/gbuffer.rs` (`pick()` + `guide_discard_flagged`): wybór spośród 8 ostatnich G-bufferów po parze `(motion vectors, depth)` oraz diagnostyka flagi `DISCARD`.
     - **Uwaga Principal NVIDIA (RTX 5070 12 GB):** `is_rr_guide_target()` w LMB łapie każdy single-mip `R8G8B8A8` RT bez depth o rozmiarze `>= 512×288` — po wdrożeniu zmierzyć wpływ na `alias_pool` / zużycie VRAM w **pościgu Lucii** (baseline `8832 / 10559 MiB`) i w razie wyraźnego wzrostu zawęzić warunek (np. do `guide_slot` lub dokładniejszego rozmiaru renderu).
   - **Zakończyć & zacommitować już zrobione lokalnie:** `progress.rs` + `paint.rs` (`window_ready` + ekran `Game is running`).
   - **Drobne fixy z checklisty LMB `v0.8.1` (bez utraty jakości):**
     - `Xbox controller rumble` (DualSense haptics tylko gdy podpięty kontroler Sony),
     - `F10 menu Advanced mode` (27 ustawień pod `M`/`Y`),
     - `FG Camera Mode` (`Projection (Default)`),
     - `Presets keep VRAM budget` + `Shader cache carry-over` + `Fewer false VBS warnings`,
     - `launcher/apps/larp-launcher/src/pagefile.rs` (`--fix-pagefile`),
     - `mouse.rs`: zbadać opóźnienie powrotu KBM po Alt-Tab (z `final_play.log.err`!) oraz `keyboard_driving = true` w profilu/hintach.
   - **Nie zapomnieć o regule env varów:** wszystkie nowe zmienne `LARP_*` z LMB `v0.8.1` nazwać **`SCARLETT_*`** poza `crates/larp-shader/`.

4. **Weryfikacja po Etapie A (`Cache: NONE`):**
   - Push → zielony build GitHub Actions (kompilacja + unit testy + `--inventory`).
   - Retest **dokładnie tej samej misji** w CapFrameX + `play.log.err` (porównanie 1:1 z `09f4356` / `232725`).
   - Testy A/B: `SCARLETT_DEFER_LISTS=1`, `bvh_quality=high`, `SCARLETT_REFLEX_CPU_BYPASS=1`, `dlss` vs `dlss-rr`.

---

### ETAP B — Pakiet **`Cache: FULL`** (Faza 5 + Sub-phase 1B — **jeden jedyny** rebuild shaderów!)

1. **Blackwell `sm_120` register relief z `LMB v0.8.1` (bit-exact `0 ULP`, ZERO `FAST_FP`!):**
   - `crates/larp-shader/src/emit/bitcode/opt/blackwell_reg.rs` (4 passy SSA + promocja do **`UR0..UR63`** przy `peak >= 80` GPRs)
   - `blackwell_cliff_table.rs`, `sm120_picks.rs`, `hot4k.rs`, `cbv_remat.rs`, `certain_loads.rs`, `lds_init.rs`, `pressure.rs`, `use_recompute.rs`, `wavec_barriers.rs`
   - Zarejestrować każdy nowy moduł `crates/larp-shader/src/` w `larp_shader::sources()` (`AGENTS.md` §1!).
2. **`Beer RR` (`rrraw/` + `emit/by_hash/rr_raw.rs` + `emit/lower/rr_raw.rs`):**
   - Naprawia czarne chromy/lustra (`Black mirrors with RR on`) oraz odbicia wody i szkła (`Water + glass reflections`).
3. **`D16_S8` depth-bias scaling:**
   - Naprawia falujące cienie reflektorów (`Headlight shadow rings`).
4. **Sub-phase 1B:**
   - Zmiana ostatnich **`254`** odniesień `LARP_*` → `SCARLETT_*` wewnątrz `crates/larp-shader/` (łącznie z `LARP_RR_RT_BLEND`), żeby uniknąć drugiego rebuilda cache w przyszłości.
5. **Świadome decyzje dot. `PS5 Pro.ini` (Visual Parity First):**
   - **Bierzemy:** `launcher.rr_raw = on`, `launcher.rt_ultra = crisp`, `texture_streaming_quality = high`, `ped_max_texture_quality = ultra`, `ped_prop_max_texture_quality = ultra`, `weapon_max_texture_quality = high`, `max_tex_upgrades_per_frame = 20`.
   - **Decyzja użytkownika (trade-off):** LMB zmienił `upscaler_mode = quality → balanced` i `local_shadow_quality = high → medium` — przed zmianą w naszym `PS5 Pro.ini` potwierdzić z użytkownikiem!

---

## 5. Pozycje zachowane z poprzednich planów & Backlog VODKA

Poniższe elementy zostały **jawnie przeniesione** do [docs/status.json](status.json) i [docs/SCARLETT_DASHBOARD.html](SCARLETT_DASHBOARD.html), żeby nic nie zginęło między czatami:

- **Sprint 2 (`v0.7.2`, `Cache: NONE`):**
  - Testy A/B: `SCARLETT_RT_FAST_BUILD_TLAS=0`, `SCARLETT_RT_PREFER_STATIC_TRACE=0`, `SCARLETT_REFLEX_CPU_BYPASS=1`, `bvh_quality=high`, `async_compute_enabled=on`
  - Fix opóźnionego powrotu myszy i klawiatury po minimalizacji / Alt-Tab (`mouse.rs` + `larp-rawinput`)
- **Sprint 3 (`v0.8.0`, `Cache: FULL`):**
  - Test A/B modeli `DLSS-RR` (`preset d|e` vs `f`) oraz `rt_directional_shadows` (po naprawie `Beer RR` i `gbuffer UNDEFINED`)
- **Backlog VODKA (do uzupełnienia po przeglądzie `v0.9.0-rc.2/3/4`):**
  - Audyt `VODKA v0.9.0-rc.2 / rc.3 / rc.4` (nowe optymalizacje CPU/VRAM/stabilności)
  - Audyt `untile_sw4kb.rs` vs `VODKA detile_gpu.rs` (`SW_64KB_S`, BC4/BC5 512×512 array)
- **Backlog / R&D:**
  - Pionowa nakładka wydajnościowa **`VI/S SCARLETT`** (`perf.rs`)
  - Faza 6: Blackwell GB20x R&D (`SER`, `OMM`, `GDeflate`, `CLAS`)

### Zasada kolizji z naszymi zmianami (w `.agents/rules/nvidia-gpu-opt.md`)
Gdy dana funkcja/optymalizacja istnieje **i u nas, i w nowym LMB/VODKA**, agent **musi** porównać kod obu wersji, wypisać **Plusy / Minusy / Ryzyko / Cache impact** i zarekomendować: *Zostawić nasze*, *Przejąć upstream*, albo *Połączyć najlepsze z obu*.

## 6. Co świadomie **POMIJAMY** z LMB `v0.8.1` (niepotrzebne dla RTX 5070 + 5700X3D)

- `Separate exe for Zen 5 CPUs` — użytkownik ma **Zen 3 (`5700X3D`)**, budujemy `scarlett-znver3.exe`.
- `FG unlocker for RTX 20/30` — RTX 5070 ma natywne MFG do `6×` w Streamline `2.14.16`.
- `gut_uma.rs` — domyślnie OFF, wysoce eksperymentalne (odłożyć na później jeśli w ogóle).
- Kosmetyczne zmiany (`CREDITS.md`, `FUNDING.yml`, `bench_route.rs`, layout launchera LMB).
- **Ważne:** po każdym ukończonym zadaniu zaktualizować **`docs/status.json`** oraz blok `<script id="scarlett-status-data">` w **`docs/SCARLETT_DASHBOARD.html`**!

---

## 6. Szybki prompt startowy do nowego czatu

> Przeczytaj `@docs/LMB_V081_PORT_PLAN.md` i `@docs/status.json` (plus sprawdź lokalny `git diff` dla `progress.rs` i `paint.rs`). Zacznij wdrażać **Etap A (`Cache: NONE`)** małymi, bezpiecznymi partiami z testami — zacznij od ostrości (`sampler.rs`, `pipeline/samplers.rs`, `sharpen.rs`, `mips.rs`) oraz połączenia `cardmem/trim.rs` backoff + `gbuffer.rs` `pick()`/`guide_discard_flagged`. **Nie** commituj ani nie pushuj dopóki wyraźnie o to nie poproszę.
