use std::time::{Duration, Instant};

use larp_ingame_ui::input::{InputKind, Key, PadButton, PadFamily};
use larp_ingame_ui::settings::value;
use larp_ingame_ui::showcase::RecordingHost;
use larp_ingame_ui::{GamePauseState, InputEvent, OverlayShell, SettingId, Settings};
use larp_ui::primitives::{FramePacket, OutputSpec};
use larp_ui::raster::{Image, render};
use larp_ui::shade::UiParams;
use larp_ui::text::{ATLAS_SIZE, TextSystem};
use larp_ui_d3d12::device::{DeviceOwnership, Gpu};
use larp_ui_d3d12::probe::{Offscreen, OffscreenFormat};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;

use super::{
    BackBuffer, Sent, TICK_ACTIVE, WANTED, admits, bench_mode, boot_settings, classic, classic_style, finish, frame_presented,
    hint_disabled, install, is_open, lock, record, route, set_pause, set_style, tick, update_back_buffer, usable,
};
use crate::host::Host;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const CHILD: &str = "LARP_TEST_INGAME_CHILD";

fn vars(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn loud_saved() -> Settings {
    Settings::defaults().with(SettingId::BootHint, value::ON).with(SettingId::PerfHud, value::HUD_EXPANDED)
}

fn quiet_saved() -> Settings {
    Settings::defaults().with(SettingId::BootHint, value::OFF).with(SettingId::PerfHud, value::HUD_OFF)
}

#[test]
fn bench_mode_is_set_by_bench_runs_only_and_the_hint_switch_only_hides_the_hint() {
    for bench in [
        vars(&[("LARP_BENCH_PROFILE", "default_profile")]),
        vars(&[("PATH", "/bin"), ("LARP_BENCH_EVENT_PATH", "x.jsonl")]),
        vars(&[("LARP_INPUT_SCRIPT", "walk.json")]),
    ] {
        assert!(bench_mode(bench.clone()), "{bench:?}");
    }
    for play in [
        vars(&[]),
        vars(&[("LARP_OVERLAY_HINT", "0")]),
        vars(&[("LARP_OVERLAY_HINT", "1")]),
        vars(&[("LARP_INPUT_SCRIPT_ANCHOR", "a"), ("LARP_UPSCALER", "dlss")]),
        vars(&[("LARP_BENCHMARK", "1")]),
    ] {
        assert!(!bench_mode(play.clone()), "{play:?}");
    }
    assert!(hint_disabled(vars(&[("LARP_OVERLAY_HINT", " 0 ")])));
    for keep in [vars(&[]), vars(&[("LARP_OVERLAY_HINT", "1")]), vars(&[("LARP_BENCH_PROFILE", "x")])] {
        assert!(!hint_disabled(keep.clone()), "{keep:?}");
    }
}

#[test]
fn the_legacy_switch_beats_the_saved_style_and_quick_is_the_default() {
    assert!(!classic_style(false, false));
    assert!(classic_style(false, true));
    assert!(classic_style(true, false));
    assert!(classic_style(true, true));
}

#[test]
fn only_a_direct_graphics_owned_buffer_is_admitted() {
    assert!(admits(false, false));
    assert!(!admits(true, false), "a staged copy, even off the present queue");
    assert!(!admits(false, true));
    assert!(!admits(true, true));
}

fn first_frame_mask(saved: Settings, bench: bool) -> (bool, u32) {
    let mut host = RecordingHost::default();
    let mut shell = OverlayShell::new(boot_settings(saved, bench), larp_ingame_ui::showcase::display_4k(), 0.0);
    shell.set_pause_state(GamePauseState::Loading, 0.0);
    shell.set_pause_state(GamePauseState::Playing, 0.5);
    let _ = shell.tick(0.6, &mut host);
    let mut packet = FramePacket::with_capacity();
    let mut text = TextSystem::new();
    let mask = shell.build(&mut packet, &mut text, OutputSpec::new(1920, 1080, 1), 1).expect("build");
    (shell.is_idle(), mask)
}

#[test]
fn a_bench_run_boots_with_nothing_to_draw_even_when_the_saved_hint_and_hud_are_on() {
    assert_eq!(first_frame_mask(loud_saved(), true), (true, 0));
    let (idle, mask) = first_frame_mask(loud_saved(), false);
    assert!(!idle && mask != 0, "the same saved settings draw outside a bench run");
}

fn run_in_child(test: &str) -> bool {
    if std::env::var(CHILD).as_deref() == Ok(test) {
        return false;
    }
    let name = format!("overlay::ingame::tests::{test}");
    let status = std::process::Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", &name, "--test-threads=1", "--nocapture"])
        .env(CHILD, test)
        .status()
        .expect("ingame test child");
    assert!(status.success(), "ingame test child: {test}: {status}");
    true
}

#[test]
fn an_idle_tick_skips_the_lock_and_a_deferred_start_wakes_it() {
    if run_in_child("an_idle_tick_skips_the_lock_and_a_deferred_start_wakes_it") {
        return;
    }
    use std::sync::atomic::Ordering::Acquire;

    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    update_back_buffer(DXGI_FORMAT_R8G8B8A8_UNORM, true);
    set_pause(GamePauseState::Playing);
    assert!(!TICK_ACTIVE.load(Acquire));
    {
        let _guard = lock();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || sender.send(tick()).unwrap());
        assert!(receiver.recv_timeout(Duration::from_secs(2)).expect("tick must not acquire STATE").is_empty());
    }

    let press = InputEvent {
        t: super::now() - 1.0,
        kind: InputKind::Pad { button: PadButton::Start, down: true, family: PadFamily::Xbox },
    };
    assert_eq!(route(press).unwrap().verdict, larp_ingame_ui::Verdict::Defer);
    assert!(!WANTED.load(Acquire));
    assert!(TICK_ACTIVE.load(Acquire));
    assert_eq!(tick().as_slice()[0].button, PadButton::Start);
    assert!(!TICK_ACTIVE.load(Acquire));

    let release = InputEvent {
        t: super::now(),
        kind: InputKind::Pad { button: PadButton::Start, down: false, family: PadFamily::Xbox },
    };
    let _ = route(release);
    let _ = route(press);
    super::release_input();
    assert!(TICK_ACTIVE.load(Acquire), "release queues a replay while the sheet is closed");
    assert_eq!(tick().as_slice()[0].button, PadButton::Start);
    assert!(!TICK_ACTIVE.load(Acquire));
}

struct Rig {
    host: &'static Host,
    gpu: Gpu,
    target: Offscreen,
    backdrop: Image,
}

impl Rig {
    fn new(host: &'static Host) -> Self {
        let queue = host.with_queue(crate::queues::GRAPHICS, |q| q.clone());
        let mut gpu = Gpu::from_queue(&host.device, &queue, DeviceOwnership::SharedEngine).expect("probe gpu");
        let mut target = Offscreen::new(&gpu, WIDTH, HEIGHT, OffscreenFormat::Srgb8).expect("offscreen");
        let rgba = (0..WIDTH * HEIGHT).flat_map(|i| [(i % 251) as u8, (i % 241) as u8, (i % 239) as u8, 255]).collect();
        let backdrop = Image { width: WIDTH, height: HEIGHT, rgba };
        target.set_backdrop(&mut gpu, &backdrop, 0).expect("backdrop");
        Self { host, gpu, target, backdrop }
    }

    fn present(&mut self) -> (bool, Image) {
        self.present_in(D3D12_RESOURCE_STATE_COPY_DEST, true, Sent::Submitted)
    }

    fn present_in(&mut self, state: D3D12_RESOURCE_STATES, admitted: bool, sent: Sent) -> (bool, Image) {
        let list = self.host.new_list().expect("Host::new_list");
        let back = self.target.keep_alive().0;
        self.target.restore(&list.list, D3D12_RESOURCE_STATE_COMMON);
        let to = |from: D3D12_RESOURCE_STATES, to: D3D12_RESOURCE_STATES| {
            if from != to {
                unsafe { list.list.ResourceBarrier(&[crate::host::transition(&back, from, to)]) };
            }
        };
        to(D3D12_RESOURCE_STATE_COMMON, state);
        let buffer = BackBuffer { resource: &back, format: DXGI_FORMAT_R8G8B8A8_UNORM, width: WIDTH, height: HEIGHT, state };
        update_back_buffer(buffer.format, admitted);
        let pending = record(self.host, &list.list, buffer, admitted);
        to(state, D3D12_RESOURCE_STATE_COMMON);
        list.close();
        self.host.execute(&[&list]);
        let drew = pending.is_some();
        finish(self.host, pending, sent);
        let shown = self.target.read(&mut self.gpu, D3D12_RESOURCE_STATE_COMMON).expect("read back");
        (drew, shown)
    }

    fn changed(&self, shown: &Image) -> usize {
        shown.rgba.chunks_exact(4).zip(self.backdrop.rgba.chunks_exact(4)).filter(|(a, b)| a != b).count()
    }

    fn glyphs_drawn(&self, shown: &Image) -> (usize, usize) {
        self.drawn_against(shown, &vec![0u8; (ATLAS_SIZE * ATLAS_SIZE) as usize])
    }

    fn drawn_against(&self, shown: &Image, other_atlas: &[u8]) -> (usize, usize) {
        let state = lock();
        let o = state.as_ref().expect("installed");
        let packet = o.packet.as_ref().expect("a drawn frame has a packet");
        let text = o.text.as_ref().expect("a drawn frame has text");
        let uploaded = o.draw.as_ref().and_then(|d| d.atlas);
        assert_eq!(uploaded, Some(text.atlas().revision()), "the drawn atlas revision is the one on the GPU");
        let with = render(packet, &self.backdrop, text.atlas().pixels(), ATLAS_SIZE, UiParams::default());
        let without = render(packet, &self.backdrop, other_atlas, ATLAS_SIZE, UiParams::default());
        let far = |a: &[u8], b: &[u8]| (0..3).map(|c| a[c].abs_diff(b[c]) as u32).sum::<u32>();
        let mut ink = 0;
        let mut matched = 0;
        for ((g, w), n) in shown.rgba.chunks_exact(4).zip(with.rgba.chunks_exact(4)).zip(without.rgba.chunks_exact(4)) {
            if far(w, n) <= 3 * 64 {
                continue;
            }
            ink += 1;
            if far(g, w) < far(g, n) {
                matched += 1;
            }
        }
        (ink, matched)
    }

    fn assert_glyphs(&self, shown: &Image, step: &str) {
        let (ink, matched) = self.glyphs_drawn(shown);
        assert!(ink > 2000, "{step}: only {ink} glyph pixels in the reference");
        assert!(matched * 100 >= ink * 95, "{step}: {matched} of {ink} glyph pixels drawn");
    }

    fn assert_new_glyphs(&self, shown: &Image, before: &[u8], step: &str) {
        let (ink, matched) = self.drawn_against(shown, before);
        assert!(ink >= 20, "{step}: only {ink} pixels use glyphs added since the last frame");
        assert!(matched * 100 >= ink * 95, "{step}: {matched} of {ink} new glyph pixels drawn");
    }
}

fn atlas_revision() -> u64 {
    lock().as_ref().and_then(|o| o.text.as_ref()).map_or(0, |t| t.atlas().revision())
}

fn atlas_pixels() -> Vec<u8> {
    lock().as_ref().and_then(|o| o.text.as_ref()).map(|t| t.atlas().pixels().to_vec()).expect("a drawn frame has text")
}

fn feed_frames(n: usize, gap: Duration) {
    for _ in 0..n {
        frame_presented();
        std::thread::sleep(gap);
    }
}

fn open_settled(rig: &mut Rig) {
    let (drew, _) = rig.present();
    assert!(!drew);
    press(Key::F10);
    assert!(is_open());
    std::thread::sleep(Duration::from_millis(700));
}

#[test]
fn glyphs_reach_the_screen_on_first_open_after_new_digits_and_on_another_tab() {
    if run_in_child("glyphs_reach_the_screen_on_first_open_after_new_digits_and_on_another_tab") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the glyph proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    open_settled(&mut rig);

    let (drew, shown) = rig.present();
    assert!(drew);
    rig.assert_glyphs(&shown, "first open");
    let first = atlas_revision();
    let before = atlas_pixels();

    press(Key::F9);
    press(Key::F9);
    feed_frames(40, Duration::from_millis(7));
    std::thread::sleep(Duration::from_millis(500));
    let (drew, shown) = rig.present();
    assert!(drew);
    rig.assert_glyphs(&shown, "new digits");
    let digits = atlas_revision();
    assert!(digits > first, "the expanded HUD's large frame rate digits were never drawn before");
    rig.assert_new_glyphs(&shown, &before, "new digits");
    let before = atlas_pixels();

    press(Key::Tab);
    std::thread::sleep(Duration::from_millis(500));
    let (drew, shown) = rig.present();
    assert!(drew);
    assert!(atlas_revision() > digits, "the new tab adds glyphs the first one never drew");
    rig.assert_glyphs(&shown, "tab switch");
    rig.assert_new_glyphs(&shown, &before, "tab switch");
}

#[test]
fn the_overlay_hands_the_buffer_back_in_the_state_it_found_it_in() {
    if run_in_child("the_overlay_hands_the_buffer_back_in_the_state_it_found_it_in") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the barrier proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    open_settled(&mut rig);
    for state in [D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT] {
        let (drew, shown) = rig.present_in(state, true, Sent::Submitted);
        assert!(drew, "{state:?}");
        rig.assert_glyphs(&shown, &format!("{state:?}"));
    }
}

#[test]
fn unfenced_frames_never_wedge_the_overlay() {
    if run_in_child("unfenced_frames_never_wedge_the_overlay") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the ring proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    open_settled(&mut rig);
    for i in 0..6 {
        feed_frames(3, Duration::from_millis(5));
        let (drew, shown) = rig.present_in(D3D12_RESOURCE_STATE_COPY_DEST, true, Sent::Unfenced);
        assert!(drew, "unfenced frame {i} was not recorded");
        assert!(rig.changed(&shown) > 1000, "unfenced frame {i} drew nothing");
        let shown_stamp = lock().as_ref().and_then(|o| o.displayed);
        assert!(shown_stamp.is_some(), "unfenced frame {i} was never marked on screen");
    }
    assert!(usable());
    let (drew, shown) = rig.present();
    assert!(drew);
    rig.assert_glyphs(&shown, "after unfenced frames");
}

#[test]
fn losing_drawable_support_closes_the_sheet_and_gives_input_back() {
    if run_in_child("losing_drawable_support_closes_the_sheet_and_gives_input_back") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the support proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    assert!(!usable(), "nothing is known about the swap chain before the first frame");
    assert!(route(key(Key::F10, true)).is_none(), "F10 goes to the previous menu until the overlay can draw");
    open_settled(&mut rig);
    let held = route(key(Key::Down, true)).expect("routed");
    assert_eq!(held.verdict, larp_ingame_ui::Verdict::Consume);

    let (drew, shown) = rig.present_in(D3D12_RESOURCE_STATE_COPY_DEST, false, Sent::Submitted);
    assert!(!drew);
    assert_eq!(rig.changed(&shown), 0);
    assert!(!is_open(), "the sheet closed the moment it could not be drawn");
    assert!(!usable());
    assert!(route(key(Key::Down, false)).is_none());

    let (drew, _) = rig.present();
    assert!(!drew || !is_open());
    assert!(usable());
    let released = route(key(Key::Down, false)).expect("routed");
    assert_eq!(released.verdict, larp_ingame_ui::Verdict::Pass, "the held key belongs to the game again");
}

#[test]
fn the_classic_style_and_bench_runs_leave_f10_to_the_full_menu() {
    if run_in_child("the_classic_style_and_bench_runs_leave_f10_to_the_full_menu") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the style proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    open_settled(&mut rig);
    set_style(true);
    assert!(classic());
    let (drew, shown) = rig.present();
    assert!(!drew);
    assert_eq!(rig.changed(&shown), 0, "the quick panel draws nothing while the classic menu owns F10");
    assert!(!is_open());
    assert!(!usable());
    assert!(route(key(Key::F10, true)).is_none());
    set_style(false);
    let _ = rig.present();
    assert!(usable());

    assert!(install(Box::new(RecordingHost::default()), loud_saved(), true));
    set_pause(GamePauseState::Playing);
    let _ = tick();
    let (drew, shown) = rig.present();
    assert!(!drew);
    assert_eq!(rig.changed(&shown), 0);
    assert!(!usable());
    assert!(route(key(Key::F10, true)).is_none());
    assert!(lock().as_ref().is_some_and(|o| o.text.is_none() && o.packet.is_none()), "a bench run allocates no text or packet");
}


fn key(key: Key, down: bool) -> InputEvent {
    InputEvent { t: super::now(), kind: InputKind::Key { key, down } }
}

fn press(k: Key) {
    route(key(k, true)).expect("overlay routes keys");
    route(key(k, false)).expect("overlay routes keys");
}

fn gpu_objects() -> bool {
    lock().as_ref().is_some_and(|o| o.draw.is_some())
}

fn settle_closed() {
    let deadline = Instant::now() + Duration::from_secs(5);
    while WANTED.load(std::sync::atomic::Ordering::Acquire) {
        assert!(Instant::now() < deadline, "the overlay never went idle after closing");
        std::thread::sleep(Duration::from_millis(50));
        let _ = tick();
    }
}

#[test]
fn a_closed_overlay_changes_no_pixel_and_makes_no_gpu_object_on_real_d3d12() {
    if run_in_child("a_closed_overlay_changes_no_pixel_and_makes_no_gpu_object_on_real_d3d12") {
        return;
    }
    let Some(host) = crate::host::host() else {
        panic!("no D3D12 device: the closed-overlay proof needs one");
    };
    let mut rig = Rig::new(host);
    assert!(install(Box::new(RecordingHost::default()), quiet_saved(), false));
    set_pause(GamePauseState::Playing);
    let _ = tick();

    let (drew, shown) = rig.present();
    assert!(!drew, "a closed overlay recorded a frame");
    assert_eq!(rig.changed(&shown), 0, "a closed overlay changed pixels");
    assert!(!gpu_objects(), "a closed overlay made GPU objects");

    press(Key::F10);
    std::thread::sleep(Duration::from_millis(700));
    let (drew, shown) = rig.present();
    assert!(drew, "the open Quick Sheet was not recorded");
    assert!(rig.changed(&shown) > 1000, "the open Quick Sheet changed {} pixels", rig.changed(&shown));

    press(Key::F10);
    settle_closed();
    let (drew, shown) = rig.present();
    assert!(!drew, "the overlay still records after closing");
    assert_eq!(rig.changed(&shown), 0, "the overlay still changes pixels after closing");
}
