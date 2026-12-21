//! Official VIrage (`https://github.com/VIrage-bench/VIrage`) benchmark integration
//! for Project Scarlett.
//!
//! Downloads and verifies the pinned `virage-v0.7.3-win-x64.zip` package into
//! `<root>/benchmark-tools/virage-v0.7.3-win-x64/` using the launcher's existing
//! `WinHttpClient` (zero new crates, zero external assets committed to Git),
//! launches `virage.exe` against `bin/scarlett-znver3.exe` with `SCARLETT_` +
//! `LARP_` env prefixes, forces Frame Generation OFF for honest base-FPS scoring,
//! and enriches VIrage's `run.json` with Scarlett's own RTX 5070 / 5700X3D metrics
//! parsed from `play.log.err`.

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Cursor},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::updater::HttpClient;

pub const VIRAGE_VERSION: &str = "0.7.3";
pub const VIRAGE_PACKAGE: &str = "virage-v0.7.3-win-x64";
pub const VIRAGE_URL: &str =
    "https://github.com/VIrage-bench/VIrage/releases/download/v0.7.3/virage-v0.7.3-win-x64.zip";
pub const VIRAGE_SHA256: &str =
    "157326c0b9a89ea5d6f0e2a7c1322a75779559e3c521ba218e2f1e714ef6be3d";
const DOWNLOAD_LIMIT: usize = 32 * 1024 * 1024;
const META_FILE: &str = "scarlett-bench.json";

/// All 10 official tracks shipped inside `virage-v0.7.3-win-x64.zip`.
pub const TRACKS: &[&str] = &[
    "virage-reference",
    "atlantic",
    "atlantic-day-night",
    "vice-city-downtown-1",
    "fast-drive",
    "jason-house",
    "abismo-key-road",
    "atlantic-coast",
    "port-gellhorn-road",
    "emerald-spring",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScarlettMetrics {
    pub cpu_active_ms: Option<f64>,
    pub gpu_active_ms: Option<f64>,
    pub vram_used_mb: Option<f64>,
    pub vram_budget_mb: Option<f64>,
    pub large_page_mib: Option<f64>,
    pub rr_sr_fallbacks: Option<u64>,
    pub trim_flaps_0_0: Option<u64>,
    pub heaps_128m_released: Option<u64>,
    pub direct_sharpen_passes: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summary {
    pub fps_mean: f64,
    pub frametime_p95_ms: f64,
    pub frametime_p99_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunMetadata {
    pub started: u64,
    pub duration_s: Option<u64>,
    pub track: String,
    pub uncapped: bool,
    pub status: String,
    pub message: Option<String>,
    pub scarlett_version: String,
    pub virage_version: String,
    pub executable: String,
    pub metrics: ScarlettMetrics,
}

#[derive(Clone, Debug)]
pub struct RunEntry {
    pub id: String,
    pub meta: RunMetadata,
    pub summary: Option<Summary>,
    pub track_hash: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub track: String,
    pub baseline_id: String,
    pub candidate_id: String,
    pub delta_fps_pct: Option<f64>,
    pub delta_p95_ms: Option<f64>,
    pub delta_p99_ms: Option<f64>,
    pub delta_vram_mb: Option<f64>,
    pub delta_cpu_ms: Option<f64>,
    pub delta_gpu_ms: Option<f64>,
}

#[derive(Deserialize)]
struct VirageTrack {
    sha256: String,
}

#[derive(Deserialize)]
struct VirageReport {
    track: Option<VirageTrack>,
    summary: Option<Summary>,
}

pub fn tools_dir(root: &Path) -> PathBuf {
    root.join("benchmark-tools")
}

pub fn install_dir(root: &Path) -> PathBuf {
    tools_dir(root).join(VIRAGE_PACKAGE)
}

pub fn runs_dir(root: &Path) -> PathBuf {
    root.join("benchmarks")
}

pub fn is_installed(root: &Path) -> bool {
    is_complete(&install_dir(root))
}

fn is_complete(dir: &Path) -> bool {
    dir.join("virage.exe").is_file()
        && dir.join("tools").join("virage.dll").is_file()
        && dir.join("tracks").is_dir()
}

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<()> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = format!("{:x}", hasher.finalize());
    ensure!(
        actual.eq_ignore_ascii_case(expected_hex),
        "VIrage SHA-256 mismatch: expected {expected_hex}, got {actual}"
    );
    Ok(())
}

/// Download and unpack official `virage-v0.7.3-win-x64.zip` into
/// `<root>/benchmark-tools/virage-v0.7.3-win-x64/`.
pub fn install_virage(root: &Path, client: &(impl HttpClient + ?Sized)) -> Result<PathBuf> {
    let target = install_dir(root);
    if is_complete(&target) {
        return Ok(target);
    }
    let bytes = client
        .get_bytes(VIRAGE_URL, DOWNLOAD_LIMIT)
        .context("Failed to download VIrage v0.7.3 from GitHub")?;
    verify_sha256(&bytes, VIRAGE_SHA256)?;
    unpack_virage_zip(root, &bytes)
}

fn unpack_virage_zip(root: &Path, zip_bytes: &[u8]) -> Result<PathBuf> {
    let tools = tools_dir(root);
    fs::create_dir_all(&tools)?;
    let target = install_dir(root);
    let staging = tempfile::tempdir_in(&tools).context("Failed to create VIrage staging dir")?;
    let mut archive =
        zip::ZipArchive::new(Cursor::new(zip_bytes)).context("Invalid VIrage zip archive")?;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        let Some(rel) = entry.enclosed_name().map(PathBuf::from) else {
            bail!("Unsafe path entry inside VIrage zip archive");
        };
        let out_path = staging.path().join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut file = fs::File::create(&out_path)?;
            io::copy(&mut entry, &mut file)?;
        }
    }

    // Handle both flat zips (`staging/virage.exe`) and wrapped zips (`staging/<dir>/virage.exe`).
    let payload_dir = if is_complete(staging.path()) {
        staging.path().to_path_buf()
    } else {
        let mut found = None;
        for entry in fs::read_dir(staging.path())?.flatten() {
            let p = entry.path();
            if p.is_dir() && is_complete(&p) {
                found = Some(p);
                break;
            }
        }
        found.context("VIrage archive missing virage.exe, tools/virage.dll, or tracks/")?
    };

    if target.exists() {
        let _ = fs::remove_dir_all(&target);
    }
    if payload_dir == staging.path() {
        let kept = staging.keep();
        fs::rename(&kept, &target)?;
    } else {
        fs::rename(&payload_dir, &target)?;
    }
    ensure!(is_complete(&target), "Installed VIrage directory is incomplete");
    Ok(target)
}

pub fn preferred_core_exe(root: &Path) -> PathBuf {
    let znver3 = root.join("bin").join("scarlett-znver3.exe");
    if znver3.is_file() {
        znver3
    } else {
        root.join("bin").join("scarlett.exe")
    }
}

pub fn read_version_label(root: &Path) -> String {
    let path = root.join("bin").join("version.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("version").and_then(|x| x.as_str()).map(String::from))
        .unwrap_or_else(|| "unknown".into())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn build_virage_command(
    package: &Path,
    core_exe: &Path,
    game_exe: &Path,
    cache_dir: &Path,
    run_dir: &Path,
    title_settings_dir: Option<&Path>,
    track: &str,
    uncapped: bool,
) -> Command {
    let mut cmd = Command::new(package.join("virage.exe"));
    cmd.current_dir(package)
        .stdin(Stdio::null())
        .arg("--track")
        .arg(track)
        .arg("--executable")
        .arg(core_exe)
        .arg("--game")
        .arg(game_exe)
        .arg("--runs")
        .arg(run_dir)
        .arg("--cache")
        .arg(cache_dir)
        .args([
            "--env-prefix",
            "SCARLETT_",
            "--env-prefix",
            "LARP_",
            "--load-dlls-env",
            "SCARLETT_LOAD_DLLS",
            "--startup-timeout",
            "900",
        ]);
    if let Some(dir) = title_settings_dir.filter(|p| p.is_dir()) {
        cmd.arg("--title-settings").arg(dir);
    }

    // Always disable Frame Generation so benchmarks reflect real rendered frames only.
    cmd.env("SCARLETT_FRAME_GENERATION", "off");
    cmd.env("LARP_FRAME_GENERATION", "off");
    cmd.env("SCARLETT_XESS_FG", "0");
    cmd.env("LARP_XESS_FG", "0");
    if uncapped {
        cmd.env("SCARLETT_VSYNC", "0");
        cmd.env("LARP_VSYNC", "0");
        cmd.env("SCARLETT_FRAME_PACING", "off");
        cmd.env("LARP_FRAME_PACING", "off");
        cmd.env("SCARLETT_FRAME_RATE", "1000");
        cmd.env("LARP_FRAME_RATE", "1000");
    }
    cmd
}

pub fn run_benchmark(
    root: &Path,
    game_exe: &Path,
    cache_dir: &Path,
    track: &str,
    uncapped: bool,
    client: &(impl HttpClient + ?Sized),
) -> Result<RunEntry> {
    ensure!(
        TRACKS.contains(&track),
        "Unknown VIrage track '{track}'"
    );
    let core_exe = preferred_core_exe(root);
    ensure!(
        core_exe.is_file(),
        "Missing Project Scarlett engine binary: {}",
        core_exe.display()
    );
    ensure!(
        game_exe.is_file(),
        "Missing game executable: {}",
        game_exe.display()
    );

    let package = if is_installed(root) {
        install_dir(root)
    } else {
        install_virage(root, client)?
    };

    let started = now_secs();
    let short_track = track.replace(' ', "-");
    let id = format!("{started}-{short_track}");
    let run_dir = runs_dir(root).join(&id);
    fs::create_dir_all(&run_dir)?;

    let title_settings = game_exe.parent().map(|p| p.join("settings"));
    let stdout = fs::File::create(run_dir.join("virage.log"))?;
    let stderr = fs::File::create(run_dir.join("virage-errors.log"))?;

    let mut meta = RunMetadata {
        started,
        duration_s: None,
        track: track.to_owned(),
        uncapped,
        status: "running".to_owned(),
        message: None,
        scarlett_version: read_version_label(root),
        virage_version: VIRAGE_VERSION.to_owned(),
        executable: core_exe
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("scarlett.exe")
            .to_owned(),
        metrics: ScarlettMetrics::default(),
    };
    write_meta(&run_dir, &meta)?;

    let mut cmd = build_virage_command(
        &package,
        &core_exe,
        game_exe,
        cache_dir,
        &run_dir,
        title_settings.as_deref(),
        track,
        uncapped,
    );
    cmd.stdout(stdout).stderr(stderr);

    let status_res = cmd.status();
    meta.duration_s = Some(now_secs().saturating_sub(started));
    match status_res {
        Ok(exit) if exit.success() => {
            meta.status = "completed".to_owned();
        }
        Ok(exit) => {
            meta.status = "failed".to_owned();
            meta.message = Some(format!(
                "VIrage exited with code {}",
                exit.code().unwrap_or(-1)
            ));
        }
        Err(e) => {
            meta.status = "failed".to_owned();
            meta.message = Some(format!("Failed to launch virage.exe: {e}"));
        }
    }

    if let Some(log_path) = find_play_log(&run_dir, root) {
        if let Ok(text) = fs::read_to_string(&log_path) {
            meta.metrics = parse_play_log_metrics(&text);
        }
    }
    write_meta(&run_dir, &meta)?;

    let (track_hash, summary) = read_virage_report(&run_dir);
    Ok(RunEntry {
        id,
        meta,
        summary,
        track_hash,
    })
}

fn find_play_log(run_dir: &Path, root: &Path) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(run_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                for candidate in ["play.log.err", "logs/play.log.err"] {
                    let c = p.join(candidate);
                    if c.is_file() {
                        return Some(c);
                    }
                }
            }
        }
    }
    let fallback = root.join("logs").join("play.log.err");
    fallback.is_file().then_some(fallback)
}

fn write_meta(dir: &Path, meta: &RunMetadata) -> Result<()> {
    let mut json = serde_json::to_vec_pretty(meta)?;
    json.push(b'\n');
    crate::atomic(&dir.join(META_FILE), &json)
}

fn read_virage_report(run_dir: &Path) -> (Option<String>, Option<Summary>) {
    let mut report: Option<VirageReport> = None;
    let direct = run_dir.join("run.json");
    if direct.is_file() {
        report = fs::read(&direct)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
    }
    if report.is_none()
        && let Ok(entries) = fs::read_dir(run_dir)
    {
        for entry in entries.flatten() {
            let p = entry.path().join("run.json");
            if p.is_file()
                && let Ok(b) = fs::read(&p)
                && let Ok(parsed) = serde_json::from_slice::<VirageReport>(&b)
            {
                report = Some(parsed);
                break;
            }
        }
    }
    match report {
        Some(r) => (r.track.map(|t| t.sha256), r.summary),
        None => (None, None),
    }
}

pub fn list_runs(root: &Path) -> Vec<RunEntry> {
    let dir = runs_dir(root);
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut runs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(id) = path.file_name().and_then(|n| n.to_str()).map(String::from) else {
            continue;
        };
        let Ok(bytes) = fs::read(path.join(META_FILE)) else {
            continue;
        };
        let Ok(meta) = serde_json::from_slice::<RunMetadata>(&bytes) else {
            continue;
        };
        let (track_hash, summary) = read_virage_report(&path);
        runs.push(RunEntry {
            id,
            meta,
            summary,
            track_hash,
        });
    }
    runs.sort_by(|a, b| (b.meta.started, &b.id).cmp(&(a.meta.started, &a.id)));
    runs
}

/// Compare the newest two completed runs sharing the same track (`runs` must be newest-first).
pub fn latest_comparison(runs: &[RunEntry]) -> Option<Comparison> {
    let cand = runs
        .iter()
        .find(|r| r.meta.status == "completed" && r.summary.is_some())?;
    let base = runs
        .iter()
        .skip_while(|r| r.id != cand.id)
        .skip(1)
        .find(|r| {
            r.meta.status == "completed"
                && r.meta.track == cand.meta.track
                && r.summary.is_some()
        })?;
    Some(compare_runs(base, cand))
}

pub fn compare_runs(baseline: &RunEntry, candidate: &RunEntry) -> Comparison {
    let (bs, cs) = (baseline.summary.as_ref(), candidate.summary.as_ref());
    let delta_fps_pct = match (bs, cs) {
        (Some(b), Some(c)) if b.fps_mean > 0.0 => {
            Some((c.fps_mean - b.fps_mean) / b.fps_mean * 100.0)
        }
        _ => None,
    };
    let delta_p95_ms = match (bs, cs) {
        (Some(b), Some(c)) => Some(c.frametime_p95_ms - b.frametime_p95_ms),
        _ => None,
    };
    let delta_p99_ms = match (bs, cs) {
        (Some(b), Some(c)) => Some(c.frametime_p99_ms - b.frametime_p99_ms),
        _ => None,
    };
    let sub = |a: Option<f64>, b: Option<f64>| Some(b? - a?);
    Comparison {
        track: candidate.meta.track.clone(),
        baseline_id: baseline.id.clone(),
        candidate_id: candidate.id.clone(),
        delta_fps_pct,
        delta_p95_ms,
        delta_p99_ms,
        delta_vram_mb: sub(baseline.meta.metrics.vram_used_mb, candidate.meta.metrics.vram_used_mb),
        delta_cpu_ms: sub(baseline.meta.metrics.cpu_active_ms, candidate.meta.metrics.cpu_active_ms),
        delta_gpu_ms: sub(baseline.meta.metrics.gpu_active_ms, candidate.meta.metrics.gpu_active_ms),
    }
}

fn parse_number_after(line: &str, key: &str) -> Option<f64> {
    let tail = line.split(key).nth(1)?;
    let token: String = tail
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    token.parse::<f64>().ok()
}

/// Extract Project Scarlett's key RTX 5070 / 5700X3D telemetry from `play.log.err`.
pub fn parse_play_log_metrics(log_text: &str) -> ScarlettMetrics {
    let mut m = ScarlettMetrics::default();
    let mut flaps = 0u64;
    let mut rr_fallbacks = 0u64;
    let mut heaps_released = None;
    for line in log_text.lines() {
        if let Some(v) = parse_number_after(line, "large_page_mib=") {
            m.large_page_mib = Some(v);
        }
        if let Some(v) = parse_number_after(line, "used_mb=")
            && line.contains("budget_mb=")
        {
            m.vram_used_mb = Some(v);
            m.vram_budget_mb = parse_number_after(line, "budget_mb=");
        }
        if line.contains("vram trim") && line.contains("0/0 MB") {
            flaps += 1;
        }
        if let Some(v) = parse_number_after(line, "heaps_128m_released=") {
            heaps_released = Some(v.max(0.0) as u64);
        }
        if line.contains("Super Resolution fallback (") {
            rr_fallbacks += 1;
        }
        if line.contains("on NGX's direct output")
            && let Some(tail) = line.split("passes,").nth(1)
        {
            let token: String = tail
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            if let Ok(v) = token.parse::<f64>() {
                m.direct_sharpen_passes = Some(v);
            }
        }
    }
    if flaps > 0 || log_text.contains("vram trim") {
        m.trim_flaps_0_0 = Some(flaps);
    }
    if rr_fallbacks > 0 {
        m.rr_sr_fallbacks = Some(rr_fallbacks);
    }
    m.heaps_128m_released = heaps_released;
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virage_command_uses_scarlett_prefixes_and_forces_fg_off() {
        let cmd = build_virage_command(
            Path::new("C:/tools/virage"),
            Path::new("C:/scarlett/bin/scarlett-znver3.exe"),
            Path::new("C:/game/game_scarlett_master.exe"),
            Path::new("C:/cache"),
            Path::new("C:/runs/1"),
            None,
            "virage-reference",
            true,
        );
        let args: Vec<&str> = cmd.get_args().filter_map(|a| a.to_str()).collect();
        assert!(args.windows(2).any(|w| w == ["--env-prefix", "SCARLETT_"]));
        assert!(args.windows(2).any(|w| w == ["--env-prefix", "LARP_"]));
        assert!(args.windows(2).any(|w| w == ["--load-dlls-env", "SCARLETT_LOAD_DLLS"]));
        let env = |k: &str| {
            cmd.get_envs()
                .find(|(ek, _)| *ek == k)
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str())
        };
        assert_eq!(env("SCARLETT_FRAME_GENERATION"), Some("off"));
        assert_eq!(env("LARP_FRAME_GENERATION"), Some("off"));
        assert_eq!(env("SCARLETT_FRAME_RATE"), Some("1000"));
        assert_eq!(env("SCARLETT_VSYNC"), Some("0"));
    }

    #[test]
    fn sha256_check_accepts_match_and_rejects_mismatch() {
        let data = b"virage-test";
        let expected = format!("{:x}", Sha256::digest(data));
        assert!(verify_sha256(data, &expected).is_ok());
        assert!(verify_sha256(data, "0000").is_err());
    }

    #[test]
    fn comparison_computes_fps_pct_and_frametime_deltas() {
        let make = |id: &str, fps: f64, p95: f64, vram: f64| RunEntry {
            id: id.into(),
            meta: RunMetadata {
                started: 1,
                duration_s: Some(60),
                track: "virage-reference".into(),
                uncapped: true,
                status: "completed".into(),
                message: None,
                scarlett_version: "v0.7.1".into(),
                virage_version: VIRAGE_VERSION.into(),
                executable: "scarlett-znver3.exe".into(),
                metrics: ScarlettMetrics {
                    vram_used_mb: Some(vram),
                    ..Default::default()
                },
            },
            summary: Some(Summary {
                fps_mean: fps,
                frametime_p95_ms: p95,
                frametime_p99_ms: p95 + 2.0,
            }),
            track_hash: None,
        };
        let c = compare_runs(
            &make("base", 40.0, 28.0, 9000.0),
            &make("cand", 50.0, 22.0, 8800.0),
        );
        assert!((c.delta_fps_pct.unwrap() - 25.0).abs() < 1e-6);
        assert!((c.delta_p95_ms.unwrap() - -6.0).abs() < 1e-6);
        assert!((c.delta_vram_mb.unwrap() - -200.0).abs() < 1e-6);
    }

    #[test]
    fn play_log_metrics_parses_scarlett_telemetry() {
        let sample = "\
info large_page_mib=2445.0
info vram used_mb=8832 budget_mb=10559
warn vram trim 0/0 MB flap
info heaps_128m_released=92
info DLSS Ray Reconstruction: Super Resolution fallback (guide)
debug   sharpening (FidelityFX CAS on DLSS's picture) per frame: 1.00 passes, 1.00 on NGX's direct output
";
        let m = parse_play_log_metrics(sample);
        assert_eq!(m.large_page_mib, Some(2445.0));
        assert_eq!(m.vram_used_mb, Some(8832.0));
        assert_eq!(m.vram_budget_mb, Some(10559.0));
        assert_eq!(m.trim_flaps_0_0, Some(1));
        assert_eq!(m.heaps_128m_released, Some(92));
        assert_eq!(m.rr_sr_fallbacks, Some(1));
        assert_eq!(m.direct_sharpen_passes, Some(1.0));
    }
}
