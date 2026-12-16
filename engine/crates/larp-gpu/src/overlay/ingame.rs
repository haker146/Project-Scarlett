use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use larp_ingame_ui::settings::value;
use larp_ingame_ui::input::InputKind;
use larp_ingame_ui::{
    DisplayInfo, FgHealth, FrameSample, GamePauseState, InputEvent, OverlayHost, OverlayShell,
    PerfStats, PerfStatus, Replays, Routed, SettingId, Settings, SheetState,
};
use larp_ui::primitives::{FramePacket, OutputSpec, Stamp};
use larp_ui::resolve::OutputMode;
use larp_ui::shade::UiParams;
use larp_ui::text::TextSystem;
use larp_ui_d3d12::device::{DeviceOwnership, Gpu};
use larp_ui_d3d12::renderer::{ExternalTarget, RenderError, UiRenderer};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use crate::host::Host;

const SAMPLES: usize = 128;
const STATUS_EVERY_S: f64 = 0.5;

const UNKNOWN: u8 = 0;
const YES: u8 = 1;
const NO: u8 = 2;

static WANTED: AtomicBool = AtomicBool::new(false);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
static TICK_ACTIVE: AtomicBool = AtomicBool::new(false);
static BENCH: AtomicBool = AtomicBool::new(false);
static CLASSIC: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicBool = AtomicBool::new(false);
static DRAWABLE: AtomicU8 = AtomicU8::new(UNKNOWN);
static STATE: Mutex<Option<Ingame>> = Mutex::new(None);

// Isolate the counters written by Present from the input-poll flags.
#[repr(align(64))]
struct PresentSamples {
    last: AtomicU64,
    head: AtomicU64,
    ring: [AtomicU64; SAMPLES],
}

static PRESENT: PresentSamples = PresentSamples {
    last: AtomicU64::new(0),
    head: AtomicU64::new(0),
    ring: [const { AtomicU64::new(0) }; SAMPLES],
};

/// The environment variables that put the overlay in bench mode: nothing is
/// drawn, neither menu opens and the pad chord never delays Start.
pub fn bench_mode(vars: impl IntoIterator<Item = (String, String)>) -> bool {
    vars.into_iter().any(|(k, _)| k.starts_with("LARP_BENCH_") || k == "LARP_INPUT_SCRIPT")
}

/// Whether `LARP_OVERLAY_HINT=0` hides the boot hint for this run.
pub fn hint_disabled(vars: impl IntoIterator<Item = (String, String)>) -> bool {
    vars.into_iter().any(|(k, v)| k == "LARP_OVERLAY_HINT" && v.trim() == "0")
}

/// Whether `LARP_OVERLAY_LEGACY=1` keeps the previous F10 menu.
pub fn legacy_forced() -> bool {
    static LEGACY: OnceLock<bool> = OnceLock::new();
    *LEGACY.get_or_init(|| std::env::var("LARP_OVERLAY_LEGACY").is_ok_and(|v| v.trim() == "1"))
}

/// Whether F10 opens the classic full menu: `LARP_OVERLAY_LEGACY=1` always
/// wins, otherwise the saved `overlay_style` decides.
pub fn classic_style(legacy_env: bool, saved_classic: bool) -> bool {
    legacy_env || saved_classic
}

/// Records the saved `overlay_style`; the quick panel stays dormant while it is classic.
pub fn set_style(classic: bool) {
    CLASSIC.store(classic, Release);
}

/// Whether F10 belongs to the classic full menu.
pub fn classic() -> bool {
    classic_style(legacy_forced(), CLASSIC.load(Acquire))
}

/// Whether this run is a bench run.
pub fn bench() -> bool {
    BENCH.load(Relaxed)
}

/// The boot settings the shell starts from: in bench mode the hint and the
/// perf HUD are forced off for this run without touching what is saved.
pub fn boot_settings(saved: Settings, bench: bool) -> Settings {
    if bench { saved.with(SettingId::BootHint, value::OFF).with(SettingId::PerfHud, value::HUD_OFF) } else { saved }
}

/// Seconds on the clock every overlay event and frame is stamped with.
pub fn now() -> f64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Starts the in-game overlay over `host`'s settings. Nothing is drawn and
/// no GPU object exists until the shell has something to show.
pub fn install(host: Box<dyn OverlayHost + Send>, saved: Settings, bench: bool) -> bool {
    BENCH.store(bench, Relaxed);
    if legacy_forced() {
        return false;
    }
    let display = host.current_display_info();
    let t = now();
    let mut shell = OverlayShell::new(boot_settings(saved, bench), display, t);
    shell.adopt_timing(&*host);
    shell.set_pause_state(GamePauseState::Loading, t);
    let ingame = Ingame {
        shell,
        host,
        text: None,
        packet: None,
        revision: 0,
        drained: PRESENT.head.load(Relaxed),
        status_at: f64::NEG_INFINITY,
        queued: Replays::default(),
        draw: None,
        in_flight: false,
        displayed: None,
    };
    let mut state = lock();
    *state = Some(ingame);
    INSTALLED.store(true, Release);
    publish(state.as_ref());
    true
}

/// Whether the overlay is installed, owns F10 and has drawn on the current
/// swap chain; when not, F10 goes to the previous menu.
pub fn usable() -> bool {
    INSTALLED.load(Acquire)
        && !FAILED.load(Relaxed)
        && !BENCH.load(Relaxed)
        && !classic()
        && DRAWABLE.load(Relaxed) == YES
}

/// Closes the Quick Sheet and hands every held key and button back to the
/// game; the presses it was deferring come back from the next `tick`.
pub fn release_input() {
    let mut state = lock();
    if let Some(o) = state.as_mut() {
        o.release(now());
    }
    publish(state.as_ref());
}

/// Whether the pad chord should run: never in bench mode.
pub fn chord_enabled() -> bool {
    INSTALLED.load(Acquire) && !BENCH.load(Relaxed)
}

/// Whether the Quick Sheet is open.
pub fn is_open() -> bool {
    OPEN.load(Acquire)
}

/// Routes one input event through the shell; `None` when the overlay is not
/// usable and the event belongs to the game and the previous menu.
pub fn route(ev: InputEvent) -> Option<Routed> {
    if !usable() {
        return None;
    }
    let mut state = lock();
    let o = state.as_mut()?;
    let routed = o.shell.handle(ev, &mut *o.host);
    publish(state.as_ref());
    Some(routed)
}

/// Routes the mouse at `(x, y)` in a client area of `client` pixels, with a
/// button edge when `down` is given; `None` before the overlay has drawn.
pub fn route_pointer(x: f32, y: f32, client: (f32, f32), down: Option<bool>) -> Option<Routed> {
    if !usable() {
        return None;
    }
    let mut state = lock();
    let o = state.as_mut()?;
    let (width, height) = o.draw.as_ref()?.size;
    let x = x * width as f32 / client.0.max(1.0);
    let y = y * height as f32 / client.1.max(1.0);
    let kind = match down {
        None => InputKind::PointerMove { x, y },
        Some(down) => InputKind::PointerButton { x, y, down, displayed: o.displayed.unwrap_or(Stamp { epoch: 0, revision: 0 }) },
    };
    let routed = o.shell.handle(InputEvent { t: now(), kind }, &mut *o.host);
    publish(state.as_ref());
    Some(routed)
}

/// Routes mouse wheel notches to the open Quick Sheet; `None` while it is closed.
pub fn route_wheel(notches: i8) -> Option<Routed> {
    if !usable() || !is_open() {
        return None;
    }
    let mut state = lock();
    let o = state.as_mut()?;
    let routed = o.shell.handle(InputEvent { t: now(), kind: InputKind::Wheel { notches } }, &mut *o.host);
    publish(state.as_ref());
    Some(routed)
}

/// Ctrl+F12: asks for a bug bundle through the overlay, which toasts it, or
/// straight when there is no overlay; `false` when refused.
pub fn bug_bundle_key() -> bool {
    if INSTALLED.load(Acquire) {
        let mut state = lock();
        if let Some(o) = state.as_mut() {
            let taken = o.shell.request_bug_bundle(now(), &mut *o.host);
            publish(state.as_ref());
            return taken;
        }
    }
    crate::bug_bundle::request()
}

pub(crate) fn bundle_view() -> Option<(Settings, DisplayInfo, PerfStats)> {
    let state = lock();
    let o = state.as_ref()?;
    Some((*o.shell.settings(), o.shell.display_info(), o.shell.telemetry().stats()))
}

/// Advances the shell's timers from the input poll and returns the pad
/// presses it hands back to the game.
pub fn tick() -> Replays {
    if !TICK_ACTIVE.load(Acquire) {
        return Replays::default();
    }
    let mut state = lock();
    let Some(o) = state.as_mut() else {
        return Replays::default();
    };
    let mut replays = o.shell.tick(now(), &mut *o.host);
    if replays.is_empty() {
        replays = std::mem::take(&mut o.queued);
    }
    publish(state.as_ref());
    replays
}

/// Whether presents may tear, which a variable-refresh display follows.
pub fn variable_refresh() -> bool {
    crate::host::tearing_allowed()
}

/// Tells the shell what the game is showing.
pub fn set_pause(pause: GamePauseState) {
    let mut state = lock();
    if let Some(o) = state.as_mut() {
        o.shell.set_pause_state(pause, now());
    }
    publish(state.as_ref());
}

#[inline(never)]
pub(crate) fn frame_presented() {
    if !INSTALLED.load(Acquire) || BENCH.load(Relaxed) {
        return;
    }
    let t = now_nanos();
    let last = PRESENT.last.swap(t, Relaxed);
    if last == 0 || t <= last {
        return;
    }
    let ms = (t - last) as f32 / 1.0e6;
    let at = PRESENT.head.load(Relaxed);
    PRESENT.ring[(at % SAMPLES as u64) as usize].store(u64::from(ms.to_bits()), Relaxed);
    PRESENT.head.store(at + 1, Release);
}

#[must_use]
pub(crate) struct Pending {
    stamp: Stamp,
    drawn_mask: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sent {
    Submitted,
    NotSubmitted,
    Unfenced,
}

#[derive(Clone, Copy)]
pub(crate) struct BackBuffer<'a> {
    pub(crate) resource: &'a ID3D12Resource,
    pub(crate) format: DXGI_FORMAT,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) state: D3D12_RESOURCE_STATES,
}

pub(crate) fn admits(staged: bool, on_present_queue: bool) -> bool {
    !staged && !on_present_queue
}

pub(crate) fn target_format(format: DXGI_FORMAT) -> Option<DXGI_FORMAT> {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM => Some(DXGI_FORMAT_R8G8B8A8_UNORM_SRGB),
        DXGI_FORMAT_B8G8R8A8_UNORM => Some(DXGI_FORMAT_B8G8R8A8_UNORM_SRGB),
        DXGI_FORMAT_R16G16B16A16_FLOAT => Some(DXGI_FORMAT_R16G16B16A16_FLOAT),
        _ => None,
    }
}

fn output_mode(rtv: DXGI_FORMAT) -> OutputMode {
    if rtv != DXGI_FORMAT_R16G16B16A16_FLOAT {
        OutputMode::SdrUnorm
    } else if crate::hdr::hdr_active() {
        OutputMode::Scrgb { paper_white_nits: crate::hdr::paper_white() }
    } else {
        OutputMode::LinearSdr
    }
}

#[inline(never)]
pub(crate) fn update_back_buffer(format: DXGI_FORMAT, admitted: bool) {
    if !INSTALLED.load(Acquire) || BENCH.load(Relaxed) {
        return;
    }
    let drawable = admitted && target_format(format).is_some();
    DRAWABLE.store(if drawable { YES } else { NO }, Relaxed);
}

#[inline(never)]
pub(crate) fn record(host: &Host, list: &ID3D12GraphicsCommandList, back: BackBuffer, admitted: bool) -> Option<Pending> {
    if !INSTALLED.load(Acquire) || BENCH.load(Relaxed) {
        return None;
    }
    let rtv = target_format(back.format).filter(|_| admitted);
    let Some(rtv) = rtv.filter(|_| !classic()) else {
        if OPEN.load(Acquire) {
            release_input();
        }
        return None;
    };
    if !WANTED.load(Acquire) {
        return None;
    }
    let mut state = lock();
    let o = state.as_mut()?;
    if o.in_flight || FAILED.load(Relaxed) {
        return None;
    }
    let target = Target { back: back.resource, rtv, width: back.width, height: back.height, state: back.state };
    match o.compose(host, list, target) {
        Ok(Some(p)) => {
            o.in_flight = true;
            Some(p)
        }
        Ok(None) => {
            publish(state.as_ref());
            None
        }
        Err(e) => {
            o.fail(host, &e);
            publish(state.as_ref());
            None
        }
    }
}

#[inline(never)]
pub(crate) fn finish(host: &Host, pending: Option<Pending>, sent: Sent) {
    let Some(pending) = pending else { return };
    let mut state = lock();
    let Some(o) = state.as_mut() else {
        return;
    };
    o.in_flight = false;
    let Some(d) = o.draw.as_mut() else {
        return;
    };
    let done = host.with_queue(crate::queues::GRAPHICS, |_| settle(d, sent));
    match done {
        Ok(true) => {
            o.shell.presented(pending.stamp, pending.drawn_mask);
            o.displayed = Some(pending.stamp);
        }
        Ok(false) => {}
        Err(e) => o.fail(host, &Fault::Render(e)),
    }
    publish(state.as_ref());
}

fn settle(d: &mut Draw, sent: Sent) -> Result<bool, RenderError> {
    let fenced = match sent {
        Sent::Submitted => d.gpu.signal_submitted().ok(),
        Sent::NotSubmitted => return d.renderer.abandon().map(|()| false),
        Sent::Unfenced => None,
    };
    match fenced {
        Some(fence) => d.renderer.submitted(fence),
        None => {
            d.renderer.retain_unfenced()?;
            d.renderer.release_after_idle(&mut d.gpu)
        }
    }
    .map(|()| true)
}

fn lock() -> MutexGuard<'static, Option<Ingame>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn publish(state: Option<&Ingame>) {
    let failed = FAILED.load(Relaxed);
    let (wanted, open, tick_active) = state.map_or((false, false, false), |o| {
        let wanted = !failed && !o.shell.is_idle();
        let open = !failed && o.shell.sheet_state() == SheetState::Open;
        let tick_active = (!failed && o.shell.needs_tick()) || !o.queued.is_empty();
        (wanted, open, tick_active)
    });
    TICK_ACTIVE.store(tick_active, Release);
    WANTED.store(wanted, Release);
    OPEN.store(open, Release);
}

fn now_nanos() -> u64 {
    (now() * 1.0e9) as u64
}

enum Fault {
    Device(windows::core::Error),
    Render(RenderError),
    Packet(larp_ui::primitives::PacketError),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Device(e) => write!(f, "device: {e}"),
            Fault::Render(e) => write!(f, "renderer: {e}"),
            Fault::Packet(e) => write!(f, "packet: {e:?}"),
        }
    }
}

impl From<windows::core::Error> for Fault {
    fn from(e: windows::core::Error) -> Self {
        Fault::Device(e)
    }
}

impl From<RenderError> for Fault {
    fn from(e: RenderError) -> Self {
        Fault::Render(e)
    }
}

#[derive(Clone, Copy)]
struct Target<'a> {
    back: &'a ID3D12Resource,
    rtv: DXGI_FORMAT,
    width: u32,
    height: u32,
    state: D3D12_RESOURCE_STATES,
}

struct Draw {
    gpu: Gpu,
    renderer: UiRenderer,
    atlas: Option<u64>,
    rtv: DXGI_FORMAT,
    mode: OutputMode,
    size: (u32, u32),
    epoch: u32,
}

unsafe impl Send for Draw {}

struct Ingame {
    shell: OverlayShell,
    host: Box<dyn OverlayHost + Send>,
    text: Option<TextSystem>,
    packet: Option<FramePacket>,
    revision: u64,
    drained: u64,
    status_at: f64,
    queued: Replays,
    draw: Option<Draw>,
    in_flight: bool,
    displayed: Option<Stamp>,
}

impl Ingame {
    fn compose(&mut self, host: &Host, list: &ID3D12GraphicsCommandList, target: Target) -> Result<Option<Pending>, Fault> {
        let t = now();
        self.drain();
        if t - self.status_at >= STATUS_EVERY_S {
            self.status_at = t;
            self.refresh_status(host, target);
        }
        let replays = self.shell.tick(t, &mut *self.host);
        if !replays.is_empty() {
            self.queued = replays;
        }
        if self.shell.is_idle() {
            return Ok(None);
        }
        let mode = output_mode(target.rtv);
        self.ready(host, target, mode)?;
        let Some(d) = self.draw.as_mut() else {
            return Ok(None);
        };
        let spec = OutputSpec::new(target.width, target.height, d.epoch);
        self.revision += 1;
        let text = self.text.get_or_insert_with(TextSystem::new);
        let packet = self.packet.get_or_insert_with(FramePacket::with_capacity);
        let mask = self.shell.build(packet, text, spec, self.revision).map_err(Fault::Packet)?;
        if mask == 0 {
            return Ok(None);
        }
        let revision = text.atlas().revision();
        if d.atlas != Some(revision) {
            let atlas = text.atlas();
            host.with_queue(crate::queues::GRAPHICS, |_| d.renderer.upload_atlas(&mut d.gpu, atlas))?;
            d.atlas = Some(revision);
        }
        d.renderer.gate().publish(mask);
        let desc = D3D12_RENDER_TARGET_VIEW_DESC {
            Format: target.rtv,
            ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let rtv = host.rtv(0, Some(target.back), Some(&desc));
        let completed = d.gpu.completed()?;
        let external = ExternalTarget {
            resource: target.back,
            rtv,
            rtv_format: target.rtv,
            width: target.width,
            height: target.height,
            initial_state: target.state,
            final_state: target.state,
            supports_srv: false,
        };
        let recorded = d.renderer.record_into_target(&d.gpu, list, packet, &external, completed)?;
        Ok(recorded.stamp.map(|stamp| Pending { stamp, drawn_mask: recorded.drawn_mask }))
    }

    fn ready(&mut self, host: &Host, target: Target, mode: OutputMode) -> Result<(), Fault> {
        let size = (target.width, target.height);
        let shell = &mut self.shell;
        host.with_queue(crate::queues::GRAPHICS, |queue| -> Result<(), Fault> {
            let d = match self.draw.as_mut() {
                Some(d) => d,
                None => {
                    let mut gpu = Gpu::from_queue(&host.device, queue, DeviceOwnership::SharedEngine)?;
                    let spec = OutputSpec::new(size.0, size.1, 1);
                    let mut renderer = UiRenderer::new(&mut gpu, spec, UiParams::default(), mode)?;
                    renderer.prepare_target(&mut gpu, target.rtv)?;
                    self.draw.insert(Draw { gpu, renderer, atlas: None, rtv: target.rtv, mode, size, epoch: 1 })
                }
            };
            if d.size != size {
                d.renderer.resize(&mut d.gpu, size.0, size.1)?;
                d.size = size;
                d.epoch = d.epoch.wrapping_add(1).max(1);
                shell.resized();
            }
            if d.rtv != target.rtv {
                d.renderer.prepare_target(&mut d.gpu, target.rtv)?;
                d.rtv = target.rtv;
            }
            if d.mode != mode {
                d.renderer.set_output_mode(mode);
                d.mode = mode;
            }
            Ok(())
        })
    }

    fn drain(&mut self) {
        let head = PRESENT.head.load(Acquire);
        let from = self.drained.max(head.saturating_sub(SAMPLES as u64));
        let busy = crate::overlay::perf::busy_share();
        for at in from..head {
            let ms = f32::from_bits(PRESENT.ring[(at % SAMPLES as u64) as usize].load(Relaxed) as u32);
            if ms.is_finite() && ms > 0.0 {
                self.shell.push_frame_sample(FrameSample {
                    frame_ms: ms,
                    gpu_ms: busy.map(|b| ms * b),
                    cpu_ms: 0.0,
                });
            }
        }
        self.drained = head;
    }

    fn refresh_status(&mut self, host: &Host, target: Target) {
        let generator = crate::dlssfg::running();
        let fg_factor = generator.map_or(1, |_| (crate::dlssfg::generated_each() + 1).min(u32::from(u8::MAX)) as u8);
        let fg = if generator.is_some() || crate::slfg::live() { FgHealth::Active } else { FgHealth::Off };
        let upscaler = if crate::dlss::live() { "DLSS" } else { "" };
        let (vram_used_gb, vram_total_gb) = host
            .video_memory()
            .map_or((0.0, 0.0), |[budget, used, ..]| (used as f32 / 1.0e9, budget as f32 / 1.0e9));
        let hdr = crate::hdr::hdr_active();
        self.shell.set_perf_status(PerfStatus {
            fg,
            fg_factor,
            upscaler,
            rt: false,
            hdr,
            reflex_cap_fps: 0,
            vram_used_gb,
            vram_total_gb,
        });
        let base = self.host.current_display_info();
        self.shell.set_display_info(DisplayInfo { width: target.width, height: target.height, hdr, ..base });
    }

    fn release(&mut self, t: f64) {
        self.shell.close(t);
        let replays = self.shell.release_input();
        if !replays.is_empty() {
            self.queued = replays;
        }
    }

    fn fail(&mut self, host: &Host, fault: &Fault) {
        static ONCE: AtomicBool = AtomicBool::new(false);
        if !ONCE.swap(true, Relaxed) {
            tracing::warn!(%fault, "in-game overlay: falling back to the previous menu");
        }
        FAILED.store(true, Relaxed);
        self.release(now());
        self.in_flight = false;
        if let Some(mut d) = self.draw.take() {
            let _ = host.with_queue(crate::queues::GRAPHICS, |_| d.renderer.release_after_idle(&mut d.gpu));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
