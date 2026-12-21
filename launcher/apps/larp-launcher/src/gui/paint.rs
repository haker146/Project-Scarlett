use super::*;
use image::{
    DynamicImage,
    imageops::{self, FilterType},
};
use larp_launcher::preflight::HealthSeverity;

const WHITE: Rgba = Rgba::hex(0xfffaff);
const SUB: Rgba = Rgba::hex(0xc9c6dc);
const CYAN: Rgba = Rgba::hex(0x67f4ed);
const PINK: Rgba = Rgba::hex(0xff5da2);
const PINK_SOFT: Rgba = Rgba::hex(0xff94b8);
const MINT: Rgba = Rgba::hex(0x2ee59d);
const AMBER: Rgba = Rgba::hex(0xffc573);
const BASE: Rgba = Rgba::hex(0x14111b);
const PANEL: Rgba = Rgba::hex(0x221e2b);
const LINE: Rgba = Rgba::hex(0x3f374f);
const DARK: Rgba = Rgba::hex(0x180a10);
const ALERT: Rgba = Rgba::hex(0x462235);
const GRAD: [Rgba; 3] = [
    Rgba::hex(0xff4f8b),
    Rgba::hex(0xff7f78),
    Rgba::hex(0xffaa5e),
];
const EMBEDDED_HERO: &[u8] = include_bytes!("../../../../assets/hero.jpg");
const EMBEDDED_ICON: &[u8] = include_bytes!("../../../../assets/scarlett_icon.png");
pub(crate) const LIST_TOP: f32 = 176.;
pub(crate) const LIST_BOTTOM: f32 = 760.;
const LIST_X: f32 = 48.;
const LIST_W: f32 = 764.;
const ROW_H: f32 = 60.;
const ROW_STRIDE: f32 = 66.;
const HEAD_H: f32 = 44.;
const WARP_H: f32 = 112.;
const SIDE_X: f32 = 844.;
const SIDE_W: f32 = 388.;
const TAB_W: [f32; 5] = [84., 104., 140., 162., 82.];

fn ty(size: f32) -> TypeToken {
    let size = size.max(12.0);
    TypeToken {
        size,
        line: size * 1.40,
        semibold: true,
    }
}
fn label(p: &mut Painter, s: &str, x: f32, y: f32, size: f32, c: Rgba) {
    p.text(s, x, y, ty(size), c, false);
}
fn fit(p: &mut Painter, s: &str, w: f32, size: f32) -> String {
    let mut t = s.chars().take(150).collect::<String>();
    if p.measure(&t, ty(size), false) > w {
        while p.measure(&t, ty(size), false) > w - 22. && !t.is_empty() {
            t.pop();
        }
        t.push('…')
    }
    t
}
fn boxy(p: &mut Painter, r: Rect, c: Rgba) {
    p.rect(r, c, 16.);
    p.border(r, LINE, 1., 16., None);
}
fn load_artwork(
    root: &Path,
    game: Option<&Path>,
    state_art: &Path,
    stem: &str,
) -> Option<DynamicImage> {
    let dirs = core::art::search_dirs(root, game.and_then(|g| g.parent()), Some(state_art));
    core::art::load_custom_image(&dirs, stem)
}
fn shade(img: &mut image::RgbaImage, s: f32, x: f32, y: f32, left: f32, floor: f32) {
    for (u, v, p) in img.enumerate_pixels_mut() {
        let a = ((u as f32 / s - x - left) / 430.).clamp(0., 1.);
        let b = ((v as f32 / s - y - 470.) / 290.).clamp(0., 1.);
        let f = (floor + (1. - floor) * a) * (1. - b * b * (3. - 2. * b));
        // Warm obsidian-plum vignette matching the Vice/Scarlett mockup (#14111b)
        for (c, k) in p.0[..3].iter_mut().zip([20., 17., 27.]) {
            *c = (k + (*c as f32 - k) * f) as u8
        }
        p.0[3] = 255;
    }
}

/// Draw crisp vector hardware silhouettes matching the Performance Profiles mockup.
fn draw_profile_icon(p: &mut Painter, index: usize, cx: f32, cy: f32, ink: Rgba, accent: Rgba) {
    match index {
        0 => {
            // Low-End PC: laptop silhouette
            p.border(Rect::new(cx - 19., cy - 13., 38., 24.), ink, 2., 3., None);
            p.rect(Rect::new(cx - 16., cy - 10., 32., 18.), ink.alpha(0.18), 2.);
            p.rect(Rect::new(cx - 24., cy + 12., 48., 4.), ink, 2.);
        }
        1 => {
            // Series S: vertical mini tower + controller badge
            p.rect(Rect::new(cx - 12., cy - 17., 20., 34.), ink, 3.);
            p.rect(Rect::new(cx - 8., cy - 13., 12., 12.), BASE, 6.);
            p.rect(Rect::new(cx + 2., cy + 3., 17., 11.), accent, 5.);
            p.rect(Rect::new(cx + 5., cy + 7., 3., 3.), BASE, 2.);
            p.rect(Rect::new(cx + 12., cy + 7., 3., 3.), BASE, 2.);
        }
        2 => {
            // Series X: monolith tower + controller
            p.rect(Rect::new(cx - 13., cy - 18., 20., 35.), ink, 3.);
            p.rect(Rect::new(cx - 8., cy - 14., 10., 3.), BASE.alpha(0.85), 1.);
            p.rect(Rect::new(cx + 2., cy + 4., 18., 11.), ink, 5.);
            p.rect(Rect::new(cx + 6., cy + 8., 3., 3.), BASE, 2.);
            p.rect(Rect::new(cx + 13., cy + 8., 3., 3.), BASE, 2.);
        }
        3 => {
            // PS5 Pro: tall curved blade + controller
            p.rect(Rect::new(cx - 13., cy - 19., 4., 36.), ink, 2.);
            p.rect(Rect::new(cx - 8., cy - 15., 7., 32.), ink.alpha(0.65), 1.);
            p.rect(Rect::new(cx, cy - 19., 4., 36.), ink, 2.);
            p.rect(Rect::new(cx + 3., cy + 5., 17., 10.), ink, 5.);
            p.rect(Rect::new(cx + 7., cy + 8., 3., 3.), BASE, 2.);
            p.rect(Rect::new(cx + 13., cy + 8., 3., 3.), BASE, 2.);
        }
        _ => {
            // High-End PC: ATX glass tower
            p.border(Rect::new(cx - 13., cy - 18., 26., 36.), ink, 2., 3., None);
            p.rect(Rect::new(cx - 9., cy - 13., 13., 16.), accent.alpha(0.32), 2.);
            p.rect(Rect::new(cx - 6., cy - 9., 7., 7.), accent, 4.);
            p.rect(Rect::new(cx + 7., cy - 13., 3., 10.), ink.alpha(0.75), 1.);
            p.rect(Rect::new(cx - 9., cy + 8., 18., 4.), ink.alpha(0.55), 1.);
        }
    }
}
fn embedded_image(bytes: &[u8]) -> Option<DynamicImage> {
    image::load_from_memory(bytes).ok()
}
fn brand_icon() -> &'static Option<DynamicImage> {
    static ICON: std::sync::OnceLock<Option<DynamicImage>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| embedded_image(EMBEDDED_ICON))
}
fn stamp_icon(img: &mut image::RgbaImage, s: f32, x: f32, y: f32, filter: FilterType) {
    if let Some(icon) = brand_icon() {
        let side = (44. * s).round().max(1.) as u32;
        let resized = icon.resize_exact(side, side, filter);
        imageops::overlay(
            img,
            &resized,
            ((x + 36.) * s).round() as i64,
            ((y + 18.) * s).round() as i64,
        );
    }
}
pub(crate) fn tab_rects(x: f32, y: f32) -> [Rect; 5] {
    let total: f32 = TAB_W.iter().sum::<f32>() + 8. * 4.;
    let mut left = x + (1280. - total) * 0.5 - 38.;
    std::array::from_fn(|i| {
        let r = Rect::new(left, y + 20., TAB_W[i], 40.);
        left += TAB_W[i] + 8.;
        r
    })
}
#[derive(Clone, Copy)]
struct VramEstimate {
    base_mib: f32,
    pro_mib: f32,
    res_mib: f32,
    rr_mib: f32,
    fg_mib: f32,
    extra_mib: f32,
    total_mib: f32,
    budget_mib: f32,
    verdict: u8, // 0 = fits, 1 = tight, 2 = over
}

fn parse_res_wh(raw: &str, fallback: Option<&str>) -> (u32, u32) {
    let pick = if raw.is_empty() || raw.eq_ignore_ascii_case("match_monitor") || raw.eq_ignore_ascii_case("default") {
        fallback.unwrap_or("2560x1440")
    } else {
        raw
    };
    let mut it = pick.split(['x', 'X', '×']);
    let w = it.next().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(2560);
    let h = it.next().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(1440);
    (w.clamp(320, 15360), h.clamp(200, 8640))
}

/// Pure port of VODKA `vram-model.json` + `budget.ts` calibrated to Project Scarlett's
/// `scarlett.toml` fields and actual DXGI budget (12% OS reserve clamped to 960..1600 MiB).
fn estimate_vram(cfg: &LmbConfig, hw: &discover::Hardware) -> VramEstimate {
    let dedicated = hw.dedicated_mib.unwrap_or(12288) as f32;
    let reserve = (dedicated * 0.12).clamp(960.0, 1600.0);
    let mut budget = (dedicated - reserve).max(2048.0);
    if cfg.graphics.card_budget > 0 {
        budget = budget.min(cfg.graphics.card_budget as f32);
    }
    let tier_high = budget >= 10240.0;
    let is_x = cfg.effective_console() == "series-x";
    let is_amd = hw.vendor == Some(0x1002);

    let (w, h) = parse_res_wh(&cfg.display.resolution, hw.resolution.as_deref());
    let out_mp = (w as f32 * h as f32) / 1_000_000.0;
    let delta_mp = out_mp - 2.0736;

    let scale = match cfg.graphics.upscaler_mode.to_ascii_lowercase().as_str() {
        "ultra-perf" | "ultra performance" => 1.0 / 3.0,
        "perf" | "performance" => 0.5,
        "balanced" => 0.58,
        "quality" | "default" => 2.0 / 3.0,
        "ultra-quality" | "ultra quality" => 0.77,
        "native" | "dlaa" => 1.0,
        _ => if is_x { 2.0 / 3.0 } else { 0.58 },
    };
    let output_adj = (delta_mp * 105.0).clamp(-120.0, 2000.0);
    let internal_adj = ((out_mp * scale * scale - 0.9216) * 260.0).clamp(-180.0, 3000.0);

    let mut base = if is_x {
        if tier_high { 7200.0 } else { 6100.0 }
    } else if tier_high {
        6150.0
    } else {
        5650.0
    };
    base += output_adj.min(0.0) + internal_adj.min(0.0);
    if is_amd {
        base += if tier_high { 120.0 } else { 260.0 };
    }
    if let Some(detail) = cfg.graphics.game.get("texture_detail") {
        if detail.eq_ignore_ascii_case("1 level down") {
            base -= if tier_high { 320.0 } else { 150.0 };
        } else if detail.eq_ignore_ascii_case("2 levels down") {
            base -= if tier_high { 560.0 } else { 250.0 };
        }
    }
    let pro_detail = is_x
        && cfg.graphics.game.get("bvh_quality").is_some_and(|v| v.eq_ignore_ascii_case("ultra"))
        && cfg
            .graphics
            .game
            .get("vehicle_max_texture_quality")
            .is_some_and(|v| v.eq_ignore_ascii_case("ultra"));
    let pro_mib = if pro_detail {
        if tier_high { 1100.0 } else { 950.0 }
    } else {
        0.0
    };
    let res_mib = output_adj.max(0.0) + internal_adj.max(0.0);
    let feature_extra = (delta_mp * 45.0).max(0.0);
    let up = cfg.graphics.upscaler.to_ascii_lowercase();
    let rr_mib = if up == "dlss-rr" {
        (if tier_high { 490.0 } else { 310.0 }) + feature_extra
    } else {
        0.0
    };
    let fg_raw = cfg.graphics.frame_generation.to_ascii_lowercase();
    let fg_base = match fg_raw.as_str() {
        "2x" => 290.0,
        "3x" => 340.0,
        "4x" | "5x" | "6x" => 390.0,
        _ => 0.0,
    };
    let alt_gen = matches!(cfg.graphics.frame_generator.to_ascii_lowercase().as_str(), "fsr" | "xess");
    let fg_mib = if fg_base > 0.0 {
        fg_base + if alt_gen { 45.0 } else { 0.0 } + feature_extra
    } else {
        0.0
    };
    let mut extra_mib = 0.0;
    if cfg.graphics.dlss_nr {
        extra_mib += 260.0 + 160.0 * (out_mp / 2.0736);
    }
    if cfg.graphics.frame_warp.eq_ignore_ascii_case("on") {
        extra_mib += (if fg_base > 0.0 { 90.0 } else { 310.0 }) + (delta_mp * 25.0).max(0.0);
    }
    if cfg.graphics.stream_budget > 0 {
        let auto = if is_x { 6236.0 } else { 3977.0 };
        let delta = ((cfg.graphics.stream_budget as f32 - auto) * 0.30).clamp(-500.0, 1200.0);
        base += delta;
    }

    let total_mib = (base + pro_mib + res_mib + rr_mib + fg_mib + extra_mib).max(512.0);
    let margin = (budget / 16.0).max(384.0);
    let verdict = if total_mib >= budget + 150.0 {
        2
    } else if total_mib + margin >= budget {
        1
    } else {
        0
    };
    VramEstimate {
        base_mib: base.max(0.0),
        pro_mib,
        res_mib,
        rr_mib,
        fg_mib,
        extra_mib,
        total_mib,
        budget_mib: budget,
        verdict,
    }
}

fn readable_mib(mib: usize) -> String {
    format!("{:.0} GB", mib as f64 / 1024.)
}
impl AppState {
    fn background(&mut self, w: u32, h: u32, s: f32, x: f32, y: f32) {
        let home = self.page == Page::Home;
        let cheap = self.live_resize;
        if (self.backdrop.width, self.backdrop.height) == (w, h) && (self.resampled || cheap) {
            if self.home_bg != home
                && let Some(other) = &mut self.alternate
            {
                std::mem::swap(&mut self.backdrop, other);
                self.home_bg = home;
            }
            return;
        }
        self.resampled = !cheap;
        let filter = if cheap {
            FilterType::Nearest
        } else {
            FilterType::Triangle
        };
        self.alternate = None;
        self.home_bg = home;
        let root = self.root.clone();
        let game = self.game.clone();
        let art_dir = self.art.clone();
        let (logo, hero) = self.sources.get_or_insert_with(|| {
            let custom_hero = load_artwork(&root, game.as_deref(), &art_dir, "launcher_hero")
                .or_else(|| embedded_image(EMBEDDED_HERO));
            (
                load_artwork(&root, game.as_deref(), &art_dir, "logo"),
                custom_hero,
            )
        });
        let (logo, hero) = (logo.as_ref(), hero.as_ref());
        self.custom_art = hero.is_some();
        self.logo_art = logo.is_some();
        let mut img = if let Some(hero) = hero {
            let mut out = image::RgbaImage::from_pixel(w, h, image::Rgba([16, 14, 32, 255]));
            let scale_x = w as f32 / hero.width().max(1) as f32;
            let scale_y = h as f32 / hero.height().max(1) as f32;
            let cover = scale_x.max(scale_y);
            let rw = (hero.width() as f32 * cover).round().max(1.) as u32;
            let rh = (hero.height() as f32 * cover).round().max(1.) as u32;
            let resized = hero.resize_exact(rw, rh, filter);
            let ox = (w as i64 - rw as i64) / 2;
            let oy = (h as i64 - rh as i64) / 2;
            imageops::overlay(&mut out, &resized, ox, oy);
            out
        } else {
            let dusk = larp_ui::backdrop::dusk(w, h);
            image::RgbaImage::from_raw(w, h, dusk.rgba).unwrap()
        };
        let mut plain = img.clone();
        shade(&mut img, s, x, y, 28., 0.16);
        if let Some(logo) = logo {
            shade(&mut plain, s, x, y, 440., 0.09);
            let mark = logo.resize_exact((356. * s) as u32, (200. * s) as u32, filter);
            imageops::overlay(
                &mut img,
                &mark,
                ((x + 40.) * s) as i64,
                ((y + 104.) * s) as i64,
            );
            stamp_icon(&mut img, s, x, y, filter);
            stamp_icon(&mut plain, s, x, y, filter);
            if !home {
                std::mem::swap(&mut img, &mut plain)
            }
            self.alternate = Some(Image {
                width: w,
                height: h,
                rgba: plain.into_raw(),
            });
        } else {
            stamp_icon(&mut img, s, x, y, filter);
        }
        self.backdrop = Image {
            width: w,
            height: h,
            rgba: img.into_raw(),
        };
        self.bg_revision += 1;
    }
    fn reduced(&self) -> bool {
        self.cfg.ui.reduce_motion || self.os_reduce || self.smoke
    }
    fn spring(&mut self, id: u32, start: f32, target: f32, token: SpringToken) -> f32 {
        let now = self.now();
        let reduced = self.reduced();
        let sp = self
            .springs
            .entry(id)
            .or_insert_with(|| Spring::at_rest(start as f64, token, now));
        if reduced {
            *sp = Spring::at_rest(target as f64, token, now)
        }
        if sp.target != target as f64 {
            sp.retarget(target as f64, now)
        }
        self.animate |= !sp.is_settled(now);
        sp.sample(now, None) as f32
    }
    fn mark(&mut self, p: &mut Painter, id: u32, r: Rect) {
        if !self.highlighted(id) {
            return;
        }
        if self.mode == InputMode::Pointer {
            p.border(r, WHITE.alpha(0.48), 1.5, 12., None);
            return;
        }
        let a = [r.x, r.y, r.w, r.h];
        let [x, y, w, h] = std::array::from_fn(|i| {
            self.spring(
                920 + i as u32,
                a[i],
                a[i],
                SpringToken {
                    k: 5200.,
                    ..SPRING_FOCUS
                },
            )
        });
        p.border(
            Rect::new(x, y, w, h).inset(-3., -3.),
            CYAN,
            2.,
            14.,
            Some((CYAN.alpha(0.22), 6.)),
        );
    }
    fn button(&mut self, p: &mut Painter, id: u32, r: Rect, s: &str, active: bool) {
        let hot = id == PLAY || id == NEXT;
        let is_tab = (NAV..NAV + 5).contains(&id);
        let radius = if is_tab { 20. } else { 12. };
        if hot || (is_tab && active) {
            p.gradient(r, GRAD, 12., radius);
            if hot {
                p.border(r, PINK.alpha(0.55), 1., radius, Some((PINK.alpha(0.28), 8.)));
            }
        } else {
            p.rect(
                r,
                if active {
                    CYAN
                } else if self.highlighted(id) {
                    Rgba::hex(0x362d4e)
                } else if is_tab {
                    Rgba::hex(0x231d38).with_alpha(200)
                } else {
                    PANEL.with_alpha(230)
                },
                radius,
            );
            if !active {
                p.border(
                    r,
                    if self.highlighted(id) {
                        PINK.alpha(0.55)
                    } else {
                        LINE
                    },
                    1.,
                    radius,
                    None,
                )
            }
        }
        let size = if id == PLAY { 24. } else if is_tab { 15. } else { 16. };
        let t = fit(p, s, r.w - 16., size);
        let dark_text = hot || active;
        p.text_center(
            &t,
            r.x + r.w * 0.5 + if id == PLAY { 12. } else { 0. },
            r.y + r.h * 0.5 + size * 0.35,
            ty(size),
            if dark_text { DARK } else { WHITE },
        );
        if id == PLAY {
            p.shape(
                Rect::new(r.x + r.w * 0.5 - 53., r.y + r.h * 0.5 - 10., 17., 20.),
                Shape::TriangleRight,
                DARK,
            );
        }
        if id != 0 {
            p.hit(id, Part::Button, r);
            self.mark(p, id, r)
        }
    }
    fn toggle(&mut self, p: &mut Painter, id: u32, x: f32, y: f32, on: bool) {
        let t = if on { 24. } else { 0. };
        let dx = self.spring(1000 + id, t, t, SPRING_TOGGLE);
        if on {
            p.gradient(Rect::new(x, y, 54., 30.), GRAD, 0., 15.);
        } else {
            p.rect(Rect::new(x, y, 54., 30.), LINE, 15.);
        }
        let knob = WHITE;
        p.rect(Rect::new(x + 4. + dx, y + 4., 22., 22.), knob, 11.)
    }
    fn back(&mut self, p: &mut Painter, x: f32, y: f32, title: &str) {
        self.button(p, BACK, Rect::new(x + 48., y + 100., 110., 42.), "‹ Back", false);
        label(p, title, x + 180., y + 131., 26., WHITE);
    }
    fn cards(&mut self, p: &mut Painter, x: f32, y: f32, enabled: bool) {
        let selected = self.selected();
        let recommended = self.recommended();
        for (i, (_, name, subtitle)) in PRESETS.iter().enumerate() {
            let r = Rect::new(x + i as f32 * 240., y, 226., 112.);
            let on = selected == Some(i);
            let rec = recommended == i;
            let bg = if rec {
                Rgba::hex(0x2d241c).with_alpha(232)
            } else if on {
                Rgba::hex(0x2e1c2f).with_alpha(236)
            } else {
                PANEL.with_alpha(216)
            };
            p.rect(r, bg, 16.);
            p.border(
                r,
                if on {
                    PINK
                } else if rec {
                    AMBER
                } else {
                    LINE
                },
                if on || rec { 2. } else { 1. },
                16.,
                if rec {
                    Some((AMBER.alpha(0.32), 7.))
                } else if on {
                    Some((PINK.alpha(0.28), 6.))
                } else {
                    None
                },
            );
            if rec {
                let pill = Rect::new(r.x + (r.w - 118.) * 0.5, y - 11., 118., 22.);
                p.rect(pill, AMBER, 11.);
                p.text_center("RECOMMENDED", pill.x + pill.w * 0.5, pill.y + 15.5, ty(12.0), DARK);
            }
            if on {
                p.rect(Rect::new(r.right() - 22., y + 12., 10., 10.), PINK, 5.);
            }
            let icon_ink = if rec { AMBER } else if on { PINK_SOFT } else { SUB };
            let icon_accent = if rec { AMBER } else { PINK };
            draw_profile_icon(p, i, r.x + r.w * 0.5, y + 34., icon_ink, icon_accent);
            p.text_center(name, r.x + r.w * 0.5, y + 74., ty(16.5), WHITE);
            let mut token = ty(12.0);
            while token.size > 11.5 && p.measure(subtitle, token, false) > r.w - 20. {
                token.size -= 0.5;
            }
            p.text_center(subtitle, r.x + r.w * 0.5, y + 96., token, SUB);
            if enabled {
                p.hit(PRESET + i as u32, Part::Button, r);
                self.mark(p, PRESET + i as u32, r);
            }
        }
    }
    pub fn paint(&mut self, spec: OutputSpec) -> Result<()> {
        let (w, h) = (spec.width, spec.height);
        // Scale proportionally to preserve the exact 1280x800 layout on maximized,
        // 1440p, and 4K windows instead of stranding the UI in a small centered box.
        let s = (w as f32 / 1280.).min(h as f32 / 800.).clamp(0.85, 2.5);
        let (x, y) = ((w as f32 / s - 1280.) / 2., (h as f32 / s - 800.) / 2.);
        self.background(w, h, s, x, y);
        self.seq += 1;
        self.animate = false;
        let mut packet = std::mem::take(&mut self.packet);
        let mut text = self.text.take().unwrap();
        text.set_scale(s);
        packet.reset(spec, self.seq);
        let mut p = Painter::new(&mut packet, &mut text);
        p.s = s;
        p.begin_slot(SLOT_MIDDLE);
        if self.page != Page::Home {
            let top = if matches!(self.page, Page::Setup(_)) {
                0.
            } else {
                y + 80.
            };
            p.rect(
                Rect::new(0., top, w as f32 / s, h as f32 / s - top),
                BASE.with_alpha(if matches!(self.page, Page::Setup(_)) {
                    155
                } else {
                    244
                }),
                0.,
            );
        }
        let slide = self.spring(900, 19., 0., SPRING_PAGE);
        if let Page::Setup(n) = self.page {
            self.setup(&mut p, x + slide, y, n)
        } else {
            self.header(&mut p, x, y);
            match self.page {
                Page::Home => self.home(&mut p, x + slide, y),
                Page::Graphics | Page::Display | Page::Controls | Page::Overlay => {
                    self.list(&mut p, x + slide, y)
                }
                Page::Tools => self.tools(&mut p, x + slide, y),
                Page::Benchmarks => self.benchmarks_view(&mut p, x + slide, y),
                Page::Shader => self.shader(&mut p, x + slide, y),
                Page::Saves => self.saves(&mut p, x + slide, y),
                Page::Snapshots => self.history(&mut p, x + slide, y),
                Page::Launching => self.launching_view(&mut p, x, y),
                Page::Crash => self.crash_view(&mut p, x + slide, y),
                Page::Setup(_) => {}
            }
        }
        if let Some(error) = self.save_error.clone()
            && !self.external
        {
            let top = if matches!(self.page, Page::Setup(_)) {
                24.
            } else {
                81.
            };
            let error = fit(&mut p, &error, 1186., 17.);
            p.rect(Rect::new(x + 35., y + top, 1210., 30.), ALERT, 6.);
            p.text_center(&error, x + 640., y + top + 21., ty(17.), PINK);
        }
        if self.now() >= self.until {
            self.until = 0.;
        }
        if self.until > 0. || self.task.is_some() {
            let off = self.spring(901, 45., 0., SPRING_TOAST);
            let r = Rect::new(x + 350., y + 732. + off, 580., 54.);
            boxy(&mut p, r, Rgba::hex(0x193846));
            let msg = if let Some(t) = &self.task {
                let n = t.progress.load(Ordering::Relaxed);
                if n == 0 {
                    format!("{}…", t.label)
                } else {
                    format!("{} · {n}", t.label)
                }
            } else {
                self.message.clone()
            };
            let undo = self.undo.is_some() && self.task.is_none();
            let t = fit(&mut p, &msg, if undo { 435. } else { 540. }, 16.);
            label(&mut p, &t, r.x + 17., r.y + 33., 16., WHITE);
            if undo {
                self.button(
                    &mut p,
                    UNDO,
                    Rect::new(r.right() - 108., r.y + 8., 98., 38.),
                    "Undo",
                    true,
                )
            }
        }
        let err = p.error();
        packet.finish();
        packet.require_atlas(text.atlas());
        self.packet = packet;
        self.text = Some(text);
        ensure!(err.is_none(), "Paint failed {err:?}");
        self.packet
            .validate(spec)
            .map_err(|e| anyhow::anyhow!("Packet {e:?}"))?;
        Ok(())
    }
    fn header(&mut self, p: &mut Painter, x: f32, y: f32) {
        // Leave a clear 44x44 window around the embedded VI/S icon stamped into the backdrop.
        let bar_bg = BASE.with_alpha(232);
        p.rect(Rect::new(0., 0., x + 36., y + 80.), bar_bg, 0.);
        p.rect(Rect::new(x + 36., 0., 44., y + 18.), bar_bg, 0.);
        p.rect(Rect::new(x + 36., y + 62., 44., 18.), bar_bg, 0.);
        p.rect(
            Rect::new(x + 80., 0., x + 1200., y + 80.),
            bar_bg,
            0.,
        );
        p.rect(Rect::new(0., y + 79., x * 2. + 1280., 1.), LINE.alpha(0.65), 0.);
        p.border(
            Rect::new(x + 36., y + 18., 44., 44.),
            PINK.alpha(0.65),
            1.,
            10.,
            None,
        );
        label(p, "PROJECT SCARLETT", x + 90., y + 40., 16., WHITE);
        p.text("GTA VI UTILITY FORK", x + 90., y + 58., ty(12.0), PINK_SOFT, false);
        if matches!(self.page, Page::Launching | Page::Crash) {
            return;
        }
        let current = self.page.tab();
        for (i, (t, r)) in TABS.iter().zip(tab_rects(x, y)).enumerate() {
            self.button(p, NAV + i as u32, r, t, current == Some(i))
        }
        // Right side: real verification badge + Windows username pill
        let (badge_text, badge_color) = match &self.release {
            Some(r) => {
                let short_ver = r.version.split('-').next().unwrap_or(&r.version);
                (format!("{short_ver} · Verified"), MINT)
            }
            None => ("Read only".to_string(), AMBER),
        };
        let user = std::env::var("USERNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "User".into());
        let user_fit = fit(p, &user, 108., 13.);
        let uw = (p.measure(&user_fit, ty(13.), false) + 24.).max(58.);
        let ur = Rect::new(x + 1244. - uw, y + 25., uw, 30.);
        p.rect(ur, PANEL.with_alpha(230), 15.);
        p.border(ur, LINE, 1., 15., None);
        p.text_center(&user_fit, ur.x + ur.w * 0.5, ur.y + 21., ty(13.), SUB);

        let bw = p.measure(&badge_text, ty(13.), false) + 28.;
        let br = Rect::new(ur.x - bw - 8., y + 25., bw, 30.);
        p.rect(br, badge_color.alpha(0.16), 15.);
        p.border(br, badge_color.alpha(0.55), 1., 15., None);
        p.rect(Rect::new(br.x + 10., br.y + 11., 8., 8.), badge_color, 4.);
        p.text(&badge_text, br.x + 23., br.y + 21., ty(13.), badge_color, false);

        if self.external && self.page != Page::Home {
            let r = Rect::new(x + 35., y + 82., 1210., 36.);
            p.rect(r, ALERT, 8.);
            label(
                p,
                "scarlett.toml changed outside the launcher",
                r.x + 16.,
                r.y + 25.,
                16.,
                PINK_SOFT,
            );
            self.button(
                p,
                EXT_RELOAD,
                Rect::new(r.right() - 262., r.y + 3., 120., 30.),
                "Reload",
                false,
            );
            self.button(
                p,
                EXT_KEEP,
                Rect::new(r.right() - 134., r.y + 3., 130., 30.),
                "Keep mine",
                false,
            );
        }
    }
    fn banner_strip(&mut self, p: &mut Painter, r: Rect, b: &Banner) {
        p.rect(r, if b.alert { ALERT } else { Rgba::hex(0x173040) }, 10.);
        p.border(
            r,
            if b.alert {
                PINK.alpha(0.5)
            } else {
                CYAN.alpha(0.4)
            },
            1.,
            10.,
            None,
        );
        let mut right = r.right() - 4.;
        for (id, text) in b.buttons.iter().rev() {
            let bw = (p.measure(text, ty(15.), false) + 28.).min(330.);
            right -= bw;
            self.button(p, *id, Rect::new(right, r.y + 4., bw, 30.), text, false);
            right -= 6.;
        }
        let room = right - r.x - 24.;
        if r.h > 38. {
            p.wrap(&b.text, r.x + 14., r.y + 25., room, ty(14.), WHITE);
            return;
        }
        let t = fit(p, &b.text, room, 15.);
        label(
            p,
            &t,
            r.x + 14.,
            r.y + r.h * 0.5 + 6.,
            15.,
            if b.alert { PINK } else { WHITE },
        );
    }
    pub(crate) fn subtitle(&self) -> String {
        let name = match self.selected() {
            Some(i) => PRESETS[i].1.to_string(),
            None => "Custom settings".to_string(),
        };
        let custom = if self.customized() {
            " · custom changes"
        } else {
            ""
        };
        format!("{name}{custom}")
    }
    fn home(&mut self, p: &mut Painter, x: f32, y: f32) {
        if !self.logo_art {
            label(p, "PROJECT", x + 48., y + 188., 44., WHITE);
            label(p, "SCARLETT", x + 48., y + 244., 54., PINK);
            let hash_line = match &self.release {
                Some(r) => {
                    let short_hash: String = r.hash.chars().take(12).collect();
                    (format!("HASH VERIFIED · {short_hash}"), MINT)
                }
                None => ("NO VERIFIED BUILD".to_string(), AMBER),
            };
            let hw = p.measure(&hash_line.0, ty(13.), false) + 32.;
            let hr = Rect::new(x + 48., y + 264., hw, 28.);
            p.rect(hr, hash_line.1.alpha(0.16), 14.);
            p.border(hr, hash_line.1.alpha(0.55), 1., 14., None);
            p.rect(Rect::new(hr.x + 10., hr.y + 10., 8., 8.), hash_line.1, 4.);
            p.text(&hash_line.0, hr.x + 24., hr.y + 20., ty(13.), hash_line.1, false);
        }
        self.button(p, PLAY, Rect::new(x + 48., y + 318., 304., 72.), "PLAY", false);
        let sub = fit(p, &self.subtitle(), 560., 17.);
        label(p, &sub, x + 50., y + 420., 17., WHITE);
        if let Some(game) = &self.game {
            let name = game
                .parent()
                .and_then(|d| d.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let t = fit(p, &name, 560., 15.);
            label(p, &t, x + 50., y + 448., 15., SUB.alpha(0.85));
        }
        let mut slot = 0.;
        for b in self.banners() {
            let rows = if b.buttons.iter().any(|(id, _)| *id == UPDATE_DISMISS) {
                2.
            } else {
                1.
            };
            if slot + rows > 2. {
                break;
            }
            self.banner_strip(
                p,
                Rect::new(x + 748., y + 96. + slot * 44., 488., 38. + (rows - 1.) * 24.),
                &b,
            );
            slot += rows;
        }
        self.health_panel(p, Rect::new(x + 748., y + 196., 488., 314.));
        label(p, "PERFORMANCE PROFILES", x + 48., y + 531., 14., PINK_SOFT);
        let enabled = self.writable();
        self.cards(p, x + 48., y + 551., enabled);
        let mut left = x + 48.;
        let game = if self.game.is_some() {
            "Change game"
        } else {
            "Choose game"
        };
        let steam = if self.installed {
            "In Steam · Add again"
        } else {
            "Add to Steam"
        };
        let mut chips = vec![
            (GAME, game.to_string(), false),
            (STEAM, steam.to_string(), false),
        ];
        if let Some(clean) = self.cleanup.label(true) {
            let armed = self.cleanup.armed();
            chips.push((if armed { CONFIRM_CLEAN } else { CLEAN }, clean, armed));
        }
        for (id, text, active) in chips {
            let bw = (p.measure(&text, ty(16.), false) + 36.).min(520.);
            self.button(p, id, Rect::new(left, y + 682., bw, 44.), &text, active);
            left += bw + 12.;
        }
    }
    fn health_panel(&mut self, p: &mut Painter, r: Rect) {
        boxy(p, r, PANEL.with_alpha(214));
        label(p, "SYSTEM HEALTH", r.x + 20., r.y + 32., 16., WHITE);
        // Real hardware summary strip
        let drv = self
            .hw
            .driver_version
            .clone()
            .unwrap_or_else(|| "N/A".into());
        let vram = self
            .hw
            .dedicated_mib
            .map(|m| format!("{:.1} GiB", m as f64 / 1024.))
            .unwrap_or_else(|| "N/A".into());
        let commit = self
            .hw
            .pagefile_mib
            .map(|m| format!("{:.1} GiB", m as f64 / 1024.))
            .unwrap_or_else(|| "N/A".into());
        let meta = fit(p, &format!("Driver {drv} · VRAM {vram} · Commit {commit}"), r.w - 40., 12.5);
        p.text(&meta, r.x + 20., r.y + 52., ty(12.5), SUB, false);
        let Some(report) = &self.health else {
            let t = if self.smoke {
                "Health checks run when the launcher opens"
            } else {
                "Checking your PC…"
            };
            label(p, t, r.x + 20., r.y + 92., 16., SUB);
            return;
        };
        let mut checks: Vec<_> = report.checks.clone();
        checks.sort_by_key(|c| match c.severity {
            HealthSeverity::Critical => 0,
            HealthSeverity::Warning => 1,
            HealthSeverity::Ok => 2,
        });
        let issues = checks
            .iter()
            .filter(|c| c.severity != HealthSeverity::Ok)
            .count();
        let (pill, color) = match issues {
            0 => ("All good".to_string(), MINT),
            1 => ("1 issue".to_string(), AMBER),
            n => (format!("{n} issues"), AMBER),
        };
        let pw = p.measure(&pill, ty(13.), false) + 24.;
        let pr = Rect::new(r.right() - pw - 18., r.y + 12., pw, 26.);
        p.rect(pr, color.alpha(0.18), 13.);
        p.text_center(&pill, pr.x + pw * 0.5, pr.y + 19., ty(13.), color);
        for (i, c) in checks.iter().take(5).enumerate() {
            let top = r.y + 66. + i as f32 * 47.;
            let dot = match c.severity {
                HealthSeverity::Critical => PINK,
                HealthSeverity::Warning => AMBER,
                HealthSeverity::Ok => MINT,
            };
            p.rect(Rect::new(r.x + 20., top + 12., 9., 9.), dot, 5.);
            let fix = match (c.id.as_str(), c.severity) {
                (_, HealthSeverity::Ok) => None,
                ("nvidia.shader_heap", _) => Some((HEAP, "Fix")),
                ("windows.developer_mode", _) => Some((DEVELOPER, "Open settings")),
                _ => None,
            };
            let room = if fix.is_some() { r.w - 196. } else { r.w - 58. };
            let t = fit(p, &c.title, room, 14.5);
            label(p, &t, r.x + 38., top + 20., 14.5, WHITE);
            let d = fit(p, &c.detail, room, 12.5);
            p.text(&d, r.x + 38., top + 38., ty(12.5), SUB, false);
            if let Some((id, text)) = fix {
                self.button(
                    p,
                    id,
                    Rect::new(r.right() - 144., top + 4., 126., 34.),
                    text,
                    false,
                );
            }
        }
    }
    fn consent(&mut self, p: &mut Painter, r: Rect) {
        boxy(p, r, PANEL);
        label(p, "Close Steam for me", r.x + 16., r.y + 29., 17., WHITE);
        let on = self.close_steam;
        self.toggle(p, CONSENT, r.right() - 72., r.y + 8., on);
        p.hit(CONSENT, Part::Toggle, r);
        self.mark(p, CONSENT, r);
    }
    fn hardware(&self) -> [(&'static str, String); 3] {
        let hw = &self.hw;
        [
            (
                "GRAPHICS",
                hw.gpu.clone().unwrap_or("System adapter".into()),
            ),
            (
                "VIDEO MEMORY",
                hw.dedicated_mib
                    .map(|n| format!("{:.1} GB", n as f64 / 1024.))
                    .unwrap_or("Unknown".into()),
            ),
            (
                "DISPLAY",
                hw.resolution
                    .clone()
                    .zip(hw.refresh)
                    .map(|(r, h)| format!("{r}  ·  {h} Hz"))
                    .unwrap_or("No active display".into()),
            ),
        ]
    }
    fn setup(&mut self, p: &mut Painter, x: f32, y: f32, n: u8) {
        let left = x + 96.;
        label(p, "PROJECT SCARLETT · SETUP", left, y + 113., 17., PINK);
        for i in 0..3 {
            p.rect(
                Rect::new(left + i as f32 * 83., y + 145., 73., 5.),
                if i < n { CYAN } else { LINE },
                3.,
            );
        }
        let back = if n == 1 && !self.cfg.meta.setup_done {
            "Quit"
        } else {
            "‹ Back"
        };
        self.button(p, BACK, Rect::new(left, y + 690., 150., 56.), back, false);
        match n {
            1 => {
                label(p, "Choose your game", left, y + 210., 40., WHITE);
                let vram_est = self.hw.dedicated_mib.map(|_| {
                    let mut c = self.cfg.clone();
                    let _ = c.apply_profile(PRESETS[1].0);
                    c
                });
                let _ = vram_est;
                for (i, (k, v)) in self.hardware().iter().enumerate() {
                    let hx = left + i as f32 * 362.;
                    label(p, k, hx, y + 244., 12., SUB);
                    let t = fit(p, v, 340., 15.);
                    label(p, &t, hx, y + 266., 15., WHITE);
                }
                // Live driver / commit / HAGS readiness strip
                let drv_ok = self.hw.driver_version.as_deref().is_some_and(|v| v >= "621.01");
                let commit_gib = self.hw.pagefile_mib.unwrap_or(0) as f64 / 1024.;
                let (hags_ok, hags_label) = match self.hw.hags_enabled {
                    Some(true) => (true, "HAGS On"),
                    Some(false) => (false, "HAGS Off"),
                    None => (false, "HAGS Unknown"),
                };
                let checks = [
                    (drv_ok, format!("Driver {}", self.hw.driver_version.as_deref().unwrap_or("N/A"))),
                    (commit_gib >= 24.0, format!("Commit {commit_gib:.1} GiB")),
                    (hags_ok, hags_label.into()),
                ];
                let mut cx = left;
                for (ok, txt) in checks {
                    let col = if ok { MINT } else { AMBER };
                    let cw = p.measure(&txt, ty(12.5), false) + 32.;
                    let cr = Rect::new(cx, y + 278., cw, 24.);
                    p.rect(cr, col.alpha(0.14), 12.);
                    p.rect(Rect::new(cr.x + 9., cr.y + 8., 8., 8.), col, 4.);
                    p.text(&txt, cr.x + 22., cr.y + 17., ty(12.5), col, false);
                    cx += cw + 8.;
                }
                let current = self
                    .game
                    .as_ref()
                    .and_then(|g| g.parent())
                    .map(Path::to_path_buf);
                let titles = self.titles.clone();
                for (i, dir) in titles.iter().take(3).enumerate() {
                    let r = Rect::new(left, y + 314. + i as f32 * 74., 1088., 64.);
                    let on = current.as_deref() == Some(dir.as_path());
                    p.rect(r, if on { Rgba::hex(0x14353e) } else { PANEL }, 14.);
                    p.border(
                        r,
                        if on { CYAN } else { LINE },
                        if on { 2. } else { 1. },
                        14.,
                        None,
                    );
                    let name = dir
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    label(p, &name, r.x + 20., r.y + 28., 19., WHITE);
                    let path = fit(p, &dir.display().to_string(), 1040., 13.);
                    p.text(&path, r.x + 20., r.y + 52., ty(13.), SUB, false);
                    let id = TITLE + i as u32;
                    p.hit(id, Part::Button, r);
                    self.mark(p, id, r);
                }
                let below = y + 300. + titles.len().min(3) as f32 * 78.;
                if titles.is_empty() {
                    label(
                        p,
                        "No game found automatically. Browse to the folder that holds the game.",
                        left,
                        below + 24.,
                        16.,
                        SUB,
                    );
                }
                let by = if titles.is_empty() {
                    below + 44.
                } else {
                    below
                };
                self.button(
                    p,
                    BROWSE,
                    Rect::new(left, by, 240., 50.),
                    "Browse folder…",
                    false,
                );
                if let Some(dir) = current.filter(|c| !titles.contains(c)) {
                    let t = fit(p, &format!("Selected · {}", dir.display()), 820., 15.);
                    label(p, &t, left + 260., by + 32., 15., CYAN);
                }
                self.button(
                    p,
                    NEXT,
                    Rect::new(left + 904., y + 690., 184., 56.),
                    "NEXT",
                    false,
                );
            }
            2 => {
                label(p, "Pick a quality preset", left, y + 210., 40., WHITE);
                let gb = self
                    .hw
                    .dedicated_mib
                    .map_or("your".to_string(), readable_mib);
                label(
                    p,
                    &format!(
                        "Recommended for your {gb} GPU: {}",
                        PRESETS[self.recommended()].1
                    ),
                    left,
                    y + 256.,
                    18.,
                    AMBER,
                );
                label(
                    p,
                    "You can change this any time on Home.",
                    left,
                    y + 290.,
                    16.,
                    SUB,
                );
                self.cards(p, x + 48., y + 330., true);
                for (i, (key, _, _)) in PRESETS.iter().enumerate() {
                    let mut c = self.cfg.clone();
                    let _ = c.apply_profile(key);
                    let est = estimate_vram(&c, &self.hw);
                    let col = match est.verdict {
                        0 => MINT,
                        1 => AMBER,
                        _ => PINK,
                    };
                    let txt = format!(
                        "Est. VRAM {:.1}–{:.1} / {:.1} GB",
                        (est.total_mib / 1024.0 - 0.3).max(0.5),
                        est.total_mib / 1024.0 + 0.3,
                        est.budget_mib / 1024.0
                    );
                    p.text(&txt, x + 48. + i as f32 * 240. + 12., y + 462., ty(12.5), col, false);
                }
                self.button(
                    p,
                    NEXT,
                    Rect::new(left + 904., y + 690., 184., 56.),
                    "NEXT",
                    false,
                );
            }
            _ => {
                label(p, "Ready to play", left, y + 210., 40., WHITE);
                let sub = fit(p, &self.subtitle(), 1000., 18.);
                label(p, &sub, left, y + 256., 18., SUB);
                if !self.steam.is_empty() && !self.installed {
                    let r = Rect::new(left, y + 300., 560., 46.);
                    boxy(p, r, PANEL);
                    label(p, "Add to Steam", r.x + 16., r.y + 29., 17., WHITE);
                    let on = self.first_steam;
                    self.toggle(p, STEAM, r.right() - 72., r.y + 8., on);
                    p.hit(STEAM, Part::Toggle, r);
                    self.mark(p, STEAM, r);
                    if self.first_steam {
                        self.consent(p, Rect::new(left, y + 358., 560., 46.));
                    }
                }
                self.button(
                    p,
                    DONE,
                    Rect::new(left + 680., y + 690., 200., 56.),
                    "Finish",
                    false,
                );
                self.button(
                    p,
                    PLAY,
                    Rect::new(left + 896., y + 690., 192., 56.),
                    "PLAY",
                    false,
                );
            }
        }
    }
    fn item_height(item: Item) -> f32 {
        match item {
            Item::Head(_) => HEAD_H,
            Item::Row(_) => ROW_STRIDE,
            Item::Warp => WARP_H,
        }
    }
    fn list(&mut self, p: &mut Painter, x: f32, y: f32) {
        let title = match self.page {
            Page::Graphics => "Graphics",
            Page::Display => "Display & HDR",
            Page::Controls => "Controls & Audio",
            _ => "Overlay & UI",
        };
        if self.page == Page::Overlay {
            self.back(p, x, y, title);
        } else {
            label(p, title, x + LIST_X, y + 140., 30., WHITE);
            if self.page == Page::Graphics {
                // Quick console profile pills (Series S | Series X | PS5 Pro) matching VODKA UX
                let selected = self.selected();
                let labels = [(1usize, "Series S"), (2usize, "Series X"), (3usize, "PS5 Pro")];
                let mut px = x + LIST_X + LIST_W - 318.;
                for (idx, name) in labels {
                    let r = Rect::new(px, y + 114., 100., 34.);
                    self.button(p, PRESET + idx as u32, r, name, selected == Some(idx));
                    px += 108.;
                }
            }
        }
        let items = self.items();
        let total: f32 = items.iter().map(|i| Self::item_height(*i)).sum();
        let view = LIST_BOTTOM - LIST_TOP;
        self.scroll_max = (total - view).max(0.);
        if std::mem::take(&mut self.reveal) {
            let mut top = 0.;
            for item in &items {
                let hh = Self::item_height(*item);
                let id = match item {
                    Item::Row(i) => ROW + *i as u32,
                    Item::Head(Section::Advanced) => ADV_TOGGLE,
                    Item::Warp => WARP_FG_OFF,
                    Item::Head(_) => 0,
                };
                if id == self.focus || (*item == Item::Warp && self.focus == WARP_BYPASS) {
                    if top < self.scroll {
                        self.scroll = top;
                    } else if top + hh > self.scroll + view {
                        self.scroll = top + hh - view;
                    }
                    break;
                }
                top += hh;
            }
        }
        self.scroll = self.scroll.clamp(0., self.scroll_max);
        let target = self.scroll;
        let sc = self.spring(902, target, target, SPRING_GENTLE);
        let clip = Rect::new(x + LIST_X - 8., y + LIST_TOP, LIST_W + 16., view);
        p.push_clip(clip);
        let mut top = y + LIST_TOP - sc;
        for item in items {
            let hh = Self::item_height(item);
            if top + hh >= y + LIST_TOP && top <= y + LIST_BOTTOM {
                match item {
                    Item::Head(section) => self.section_head(p, x, top, section),
                    Item::Row(i) => self.row(p, x, top, i),
                    Item::Warp => self.warp(p, x, top),
                }
            }
            top += hh;
        }
        p.pop_clip();
        if self.scroll_max > 0. {
            let bar = view * view / (view + self.scroll_max);
            let at = (view - bar) * (sc / self.scroll_max).clamp(0., 1.);
            p.rect(
                Rect::new(x + LIST_X + LIST_W + 10., y + LIST_TOP + at, 4., bar),
                LINE,
                2.,
            );
        }
        self.side(p, x, y);
    }
    fn section_head(&mut self, p: &mut Painter, x: f32, top: f32, section: Section) {
        if section != Section::Advanced {
            label(p, section.title(), x + LIST_X + 4., top + 30., 17., PINK);
            return;
        }
        let r = Rect::new(x + LIST_X, top + 4., LIST_W, HEAD_H - 8.);
        p.rect(r, PANEL.with_alpha(200), 10.);
        let (w, h, shape) = if self.advanced {
            (12., 8., Shape::TriangleDown)
        } else {
            (8., 12., Shape::TriangleRight)
        };
        p.shape(
            Rect::new(r.x + 20. - w * 0.5, r.y + 18. - h * 0.5, w, h),
            shape,
            PINK,
        );
        label(
            p,
            section.title(),
            r.x + 34.,
            r.y + 25.,
            17.,
            PINK,
        );
        let n = self.advanced_changes();
        if n > 0 {
            let badge = format!("{n} changed");
            let bw = p.measure(&badge, ty(13.), false) + 20.;
            let br = Rect::new(r.right() - bw - 12., r.y + 6., bw, 24.);
            p.rect(br, AMBER.alpha(0.22), 12.);
            p.text_center(&badge, br.x + bw * 0.5, br.y + 17., ty(13.), AMBER);
        }
        p.hit(ADV_TOGGLE, Part::Button, r);
        self.mark(p, ADV_TOGGLE, r);
    }
    fn warp(&mut self, p: &mut Painter, x: f32, top: f32) {
        let r = Rect::new(x + LIST_X, top + 4., LIST_W, WARP_H - 10.);
        p.rect(r, ALERT, 12.);
        p.border(r, PINK.alpha(0.6), 1., 12., None);
        label(
            p,
            "Frame Warp conflicts with frame generation",
            r.x + 16.,
            r.y + 28.,
            17.,
            PINK,
        );
        let detail = "Turn frame generation off, or allow both with the experimental bypass.";
        let d = fit(p, detail, LIST_W - 32., 14.);
        p.text(&d, r.x + 16., r.y + 52., ty(14.), WHITE, false);
        self.button(
            p,
            WARP_FG_OFF,
            Rect::new(r.x + 16., r.y + 62., 170., 34.),
            "Disable FG",
            false,
        );
        self.button(
            p,
            WARP_BYPASS,
            Rect::new(r.x + 198., r.y + 62., 280., 34.),
            "Allow experimental bypass",
            false,
        );
    }
    fn row(&mut self, p: &mut Painter, x: f32, top: f32, i: usize) {
        let row = ROWS[i];
        let id = ROW + i as u32;
        let r = Rect::new(x + LIST_X, top, LIST_W, ROW_H);
        let enabled = self.enabled(i);
        let a = if enabled { 1. } else { 0.42 };
        p.rect(
            r,
            PANEL.with_alpha(if self.highlighted(id) { 255 } else { 220 }),
            12.,
        );
        let t = fit(p, row.title, 380., 17.);
        label(p, &t, r.x + 18., r.y + 37., 17., WHITE.alpha(a));
        if !enabled {
            p.hit(id, Part::Label, r);
            self.mark(p, id, r);
            let v = fit(p, &self.value_label(i), 300., 16.);
            p.text_right(&v, r.right() - 20., r.y + 37., ty(16.), SUB.alpha(a), false);
            return;
        }
        let typing = self
            .typing
            .as_ref()
            .filter(|(t, _)| *t == i)
            .map(|(_, s)| s.clone());
        match row.kind {
            Kind::Toggle => {
                let on = (row.get)(&self.cfg) == "on";
                p.hit(id, Part::Toggle, r);
                self.toggle(p, id, r.right() - 74., r.y + 15., on);
            }
            Kind::Slider { min, max, .. } => {
                let raw = (row.get)(&self.cfg);
                let v = raw.parse::<i32>().unwrap_or(min);
                let track = Rect::new(r.right() - 330., r.y + 27., 200., 6.);
                let f = ((v - min) as f32 / (max - min).max(1) as f32).clamp(0., 1.);
                p.hit(id, Part::Row, r);
                p.rect(track, LINE, 3.);
                p.gradient(Rect::new(track.x, track.y, (track.w * f).max(6.), 6.), GRAD, 0., 3.);
                p.rect(
                    Rect::new(track.x + track.w * f - 9., r.y + 21., 18., 18.),
                    WHITE,
                    9.,
                );
                p.hit(id, Part::SliderTrack, track);
                p.text_right(
                    &row.label(&raw),
                    r.right() - 20.,
                    r.y + 37.,
                    ty(16.),
                    WHITE,
                    true,
                );
            }
            Kind::Text => {
                let shown = match &typing {
                    Some(s) => format!("{s}|"),
                    None => {
                        let v = (row.get)(&self.cfg);
                        if v.is_empty() { "None".into() } else { v }
                    }
                };
                let field = Rect::new(r.right() - 340., r.y + 10., 320., 40.);
                p.rect(field, BASE, 8.);
                p.border(
                    field,
                    if typing.is_some() { CYAN } else { LINE },
                    1.,
                    8.,
                    None,
                );
                let v = fit(p, &shown, 296., 15.);
                label(p, &v, field.x + 12., field.y + 27., 15., WHITE);
                p.hit(id, Part::Row, r);
                p.hit(id, Part::Value, field);
            }
            _ => {
                let shown = match &typing {
                    Some(s) => format!("{s}| fps · Enter"),
                    None => self.value_label(i),
                };
                p.hit(id, Part::Row, r);
                let left = Rect::new(r.right() - 330., r.y + 10., 40., 40.);
                let right = Rect::new(r.right() - 56., r.y + 10., 40., 40.);
                p.shape(left.inset(13., 12.), Shape::TriangleLeft, SUB);
                p.shape(right.inset(13., 12.), Shape::TriangleRight, SUB);
                let v = fit(p, &shown, 220., 16.);
                p.text_center(
                    &v,
                    r.right() - 173.,
                    r.y + 37.,
                    ty(16.),
                    if typing.is_some() { CYAN } else { WHITE },
                );
                p.hit(id, Part::StepLeft, left);
                p.hit(id, Part::StepRight, right);
            }
        }
        self.mark(p, id, r);
    }
    fn side(&mut self, p: &mut Painter, x: f32, y: f32) {
        let focus = if self.mode == InputMode::Pointer {
            self.hover.unwrap_or(self.focus)
        } else {
            self.focus
        };
        let mut card_top = y + LIST_TOP + 22.;
        if self.page == Page::Graphics {
            let est = estimate_vram(&self.cfg, &self.hw);
            let vr = Rect::new(x + SIDE_X, card_top, SIDE_W, 114.);
            boxy(p, vr, PANEL.with_alpha(232));
            let v_col = match est.verdict {
                0 => MINT,
                1 => AMBER,
                _ => PINK,
            };
            let v_label = match est.verdict {
                0 => "Fits",
                1 => "Tight",
                _ => "Over budget",
            };
            let low = (est.total_mib / 1024.0 - 0.3).max(0.5);
            let high = est.total_mib / 1024.0 + 0.3;
            let bud = est.budget_mib / 1024.0;
            label(p, "VRAM", vr.x + 18., vr.y + 28., 14., WHITE);
            p.text_right(
                &format!("{low:.1}–{high:.1} of {bud:.1} GB"),
                vr.right() - 18.,
                vr.y + 28.,
                ty(13.5),
                v_col,
                true,
            );
            let bar = Rect::new(vr.x + 18., vr.y + 42., vr.w - 36., 12.);
            p.rect(bar, BASE, 6.);
            let scale_max = (est.total_mib).max(est.budget_mib * 1.08).max(1.0);
            let segs = [
                (est.base_mib, Rgba::hex(0x67f4ed)),
                (est.pro_mib, Rgba::hex(0xffc573)),
                (est.res_mib, Rgba::hex(0x9d7cff)),
                (est.rr_mib, Rgba::hex(0xff5da2)),
                (est.fg_mib + est.extra_mib, Rgba::hex(0xff9184)),
            ];
            let mut sx = bar.x;
            for (mib, col) in segs {
                if mib <= 0.0 {
                    continue;
                }
                let sw = ((mib / scale_max) * bar.w).min(bar.right() - sx);
                if sw > 1.0 {
                    p.rect(Rect::new(sx, bar.y, sw, bar.h), col, 4.);
                    sx += sw;
                }
            }
            let lim_x = bar.x + ((est.budget_mib / scale_max) * bar.w).clamp(2.0, bar.w - 2.0);
            p.rect(Rect::new(lim_x - 1., bar.y - 3., 2., bar.h + 6.), WHITE, 1.);
            let hint = if est.verdict == 2 && self.cfg.graphics.upscaler == "dlss-rr" {
                "Over budget · Try DLSS SR instead of RR"
            } else if est.verdict == 1 {
                "Tight · Distant textures may soften"
            } else {
                "Comfortable headroom for this GPU"
            };
            p.text(&format!("{v_label} · {hint}"), vr.x + 18., vr.y + 76., ty(12.0), SUB, false);
            p.text(
                &format!(
                    "Base {:.1} · Res {:.1} · RR {:.1} · FG {:.1} GB",
                    (est.base_mib + est.pro_mib) / 1024.0,
                    est.res_mib / 1024.0,
                    est.rr_mib / 1024.0,
                    (est.fg_mib + est.extra_mib) / 1024.0
                ),
                vr.x + 18.,
                vr.y + 98.,
                ty(12.0),
                SUB.alpha(0.85),
                false,
            );
            card_top = vr.bottom() + 14.;
        }
        let r = Rect::new(x + SIDE_X, card_top, SIDE_W, 200.);
        boxy(p, r, PANEL.with_alpha(230));
        let row = (ROW..TITLE)
            .contains(&focus)
            .then(|| (focus - ROW) as usize)
            .and_then(|i| ROWS.get(i));
        if let Some(row) = row {
            label(p, "SETTINGS OVERVIEW", r.x + 20., r.y + 24., 12., PINK_SOFT);
            let t = fit(p, row.title, SIDE_W - 40., 18.);
            label(p, &t, r.x + 20., r.y + 48., 18., WHITE);
            p.wrap(row.help, r.x + 20., r.y + 78., SIDE_W - 40., ty(14.5), SUB);
            if HDR_DETAIL.contains(&row.key) && !self.cfg.display.hdr {
                label(
                    p,
                    "Turn on HDR to change this.",
                    r.x + 20.,
                    r.bottom() - 42.,
                    13.5,
                    AMBER,
                );
            }
        } else {
            label(p, "SETTINGS OVERVIEW", r.x + 20., r.y + 24., 12., PINK_SOFT);
            label(p, "Project Scarlett", r.x + 20., r.y + 48., 18., WHITE);
            p.wrap(
                "Changes save automatically to scarlett.toml. Use Undo in the toast at the bottom to revert.",
                r.x + 20.,
                r.y + 78.,
                SIDE_W - 40.,
                ty(14.5),
                SUB,
            );
        }
        p.text(
            "Config: scarlett.toml · Auto-save",
            r.x + 20.,
            r.bottom() - 18.,
            ty(12.0),
            MINT,
            false,
        );
        if self.undo.is_some() {
            self.button(
                p,
                UNDO,
                Rect::new(r.right() - 88., r.bottom() - 36., 70., 26.),
                "Undo",
                false,
            );
        }
        if self.page == Page::Display {
            let pr = Rect::new(x + SIDE_X, r.bottom() + 18., SIDE_W, 186.);
            boxy(p, pr, PANEL.with_alpha(230));
            label(p, "HDR CALIBRATION PREVIEW", pr.x + 20., pr.y + 28., 13., PINK_SOFT);
            let capable = self.hw.selected_hdr_capable(&self.cfg.display.monitor);
            let status = if !capable {
                ("Display HDR not reported", AMBER)
            } else if self.cfg.display.hdr {
                ("HDR active", MINT)
            } else {
                ("HDR capable (off)", SUB)
            };
            label(p, status.0, pr.x + 20., pr.y + 54., 15., status.1);
            let bar = Rect::new(pr.x + 20., pr.y + 74., pr.w - 40., 22.);
            p.gradient(bar, [Rgba::hex(0x0b0a14), Rgba::hex(0xff5da2), Rgba::hex(0xfff5d6)], 0., 8.);
            let peak = self.cfg.display.hdr_peak_nits.max(200);
            let paper = self.cfg.display.hdr_paper_white.min(peak);
            let marker = (paper as f32 / peak as f32).clamp(0.02, 0.98);
            p.rect(Rect::new(bar.x + bar.w * marker - 1.5, bar.y - 4., 3., bar.h + 8.), WHITE, 1.);
            p.text("0 nits", bar.x, bar.bottom() + 20., ty(12.), SUB, false);
            p.text_right(
                &format!("Peak {peak} nits"),
                bar.right(),
                bar.bottom() + 20.,
                ty(12.),
                AMBER,
                false,
            );
            p.text(
                &format!("Paper white: {paper} nits · Rec.2020 scale"),
                pr.x + 20.,
                pr.bottom() - 22.,
                ty(12.5),
                SUB,
                false,
            );
            return;
        }
        if self.page == Page::Controls {
            let pr = Rect::new(x + SIDE_X, r.bottom() + 18., SIDE_W, 196.);
            boxy(p, pr, PANEL.with_alpha(230));
            label(p, "INPUT DEVICE STATUS", pr.x + 20., pr.y + 28., 13., PINK_SOFT);
            let ds = self.hw.dualsense_connected;
            let (st, col) = if ds {
                ("DualSense Connected (HID)", MINT)
            } else {
                ("DualSense Not Detected", SUB)
            };
            p.rect(Rect::new(pr.x + 20., pr.y + 44., 10., 10.), col, 5.);
            label(p, st, pr.x + 38., pr.y + 54., 15., col);
            // Detailed DualSense vector silhouette matching the mockup (no fake latency number)
            let cx = pr.x + pr.w * 0.5;
            let cy = pr.y + 118.;
            let shell = if ds { PINK.alpha(0.85) } else { LINE };
            let glow = if ds { Some((PINK.alpha(0.24), 6.)) } else { None };
            // Grips + main body
            p.rect(Rect::new(cx - 86., cy + 4., 40., 46.), BASE.with_alpha(230), 16.);
            p.rect(Rect::new(cx + 46., cy + 4., 40., 46.), BASE.with_alpha(230), 16.);
            p.rect(Rect::new(cx - 72., cy - 28., 144., 50.), BASE.with_alpha(230), 18.);
            p.border(Rect::new(cx - 86., cy + 4., 40., 46.), shell, 1.5, 16., glow);
            p.border(Rect::new(cx + 46., cy + 4., 40., 46.), shell, 1.5, 16., glow);
            p.border(Rect::new(cx - 72., cy - 28., 144., 50.), shell, 1.5, 18., glow);
            // Touchpad with lightbar strip
            p.rect(Rect::new(cx - 32., cy - 22., 64., 24.), if ds { Rgba::hex(0x2d1c34) } else { PANEL }, 6.);
            p.rect(Rect::new(cx - 28., cy - 22., 56., 2.5), if ds { PINK } else { LINE }, 1.);
            // D-pad (left)
            p.rect(Rect::new(cx - 57., cy - 10., 6., 18.), SUB.alpha(0.8), 2.);
            p.rect(Rect::new(cx - 63., cy - 4., 18., 6.), SUB.alpha(0.8), 2.);
            // Face buttons (right) in PlayStation colors
            p.rect(Rect::new(cx + 47., cy - 13., 7., 7.), MINT, 4.); // △
            p.rect(Rect::new(cx + 55., cy - 5., 7., 7.), PINK, 4.); // ○
            p.rect(Rect::new(cx + 47., cy + 3., 7., 7.), CYAN, 4.); // ×
            p.rect(Rect::new(cx + 39., cy - 5., 7., 7.), Rgba::hex(0xc084fc), 4.); // □
            // Twin analog sticks
            p.border(Rect::new(cx - 32., cy + 9., 18., 18.), shell, 1.5, 9., None);
            p.border(Rect::new(cx + 14., cy + 9., 18., 18.), shell, 1.5, 9., None);
            p.rect(Rect::new(cx - 27., cy + 14., 8., 8.), SUB.alpha(0.75), 4.);
            p.rect(Rect::new(cx + 19., cy + 14., 8., 8.), SUB.alpha(0.75), 4.);
            p.text(
                "Haptics & adaptive triggers via USB / HID",
                pr.x + 20.,
                pr.bottom() - 18.,
                ty(12.5),
                SUB,
                false,
            );
            return;
        }
        if self.page != Page::Graphics {
            return;
        }
        let mut top = r.bottom() + 16.;
        let guards = self.guardrails.clone();
        for (g, guard) in guards.iter().enumerate() {
            let color = match guard.severity {
                frontier::GuardrailSeverity::Conflict => PINK,
                frontier::GuardrailSeverity::Warning => AMBER,
                frontier::GuardrailSeverity::Info => CYAN,
            };
            let width = SIDE_W - 32.;
            let title_type = TypeToken {
                line: 21.,
                ..ty(17.)
            };
            let detail_type = TypeToken {
                line: 20.,
                ..ty(16.)
            };
            let title_h = p.wrapped_height(&guard.title, width, title_type);
            let detail_h = p.wrapped_height(&guard.detail, width, detail_type);
            let buttons_top = title_h + detail_h + 15.;
            let height = buttons_top + guard.fixes.len() as f32 * 40. + 10.;
            if top + height > y + LIST_BOTTOM {
                break;
            }
            let gr = Rect::new(x + SIDE_X, top, SIDE_W, height);
            p.rect(gr, PANEL.with_alpha(235), 12.);
            p.border(gr, color.alpha(0.5), 1., 12., None);
            let left = gr.x + 16.;
            p.wrap(&guard.title, left, top + 25., width, title_type, color);
            p.wrap(
                &guard.detail,
                left,
                top + 28. + title_h,
                width,
                detail_type,
                SUB,
            );
            for (f, fix) in guard.fixes.iter().enumerate() {
                self.button(
                    p,
                    GUARD + g as u32 * 4 + f as u32,
                    Rect::new(left, top + buttons_top + f as f32 * 40., width, 34.),
                    &fix.label,
                    false,
                );
            }
            top += height + 10.;
        }
    }
    fn tile(&mut self, p: &mut Painter, id: u32, r: Rect, title: &str, sub: &str) {
        p.rect(
            r,
            if self.highlighted(id) {
                Rgba::hex(0x2a2542)
            } else {
                PANEL.with_alpha(235)
            },
            16.,
        );
        p.border(r, LINE, 1., 16., None);
        let t = fit(p, title, r.w - 110., 19.);
        label(p, &t, r.x + 20., r.y + 40., 19., WHITE);
        let s = fit(p, sub, r.w - 40., 14.);
        p.text(&s, r.x + 20., r.y + 70., ty(14.), SUB, false);
        p.hit(id, Part::Button, r);
        self.mark(p, id, r);
    }
    fn heap_line(&self) -> String {
        match &self.heap {
            Some(r) => match r.state {
                nv_heap::State::Offer => format!(
                    "Raise to {} MB{}",
                    r.target,
                    r.last_read
                        .map_or(String::new(), |v| format!(" · now {v} MB"))
                ),
                nv_heap::State::Adequate | nv_heap::State::Verified => {
                    format!("OK · {} MB", r.last_read.unwrap_or(r.target))
                }
                state => format!("{state:?} · Retry"),
            },
            None => self.heap_status.clone(),
        }
    }
    fn tools(&mut self, p: &mut Painter, x: f32, y: f32) {
        label(p, "Tools", x + 48., y + 140., 30., WHITE);
        let cache = self.cache_dir().display().to_string();
        let overrides = self.cfg.overrides.len();
        let steam = if self.installed {
            "Already in Steam · Add again".to_string()
        } else if self.steam.is_empty() {
            "Sign into Steam once first".to_string()
        } else {
            "Shortcut with artwork".to_string()
        };
        let report = if self.include_save {
            "Zip of logs · includes latest save"
        } else {
            "Zip of logs for a bug report"
        };
        let tiles: [(u32, &str, String); 12] = [
            (SHADERS, "Shader cache", cache),
            (
                SAVES,
                "Save manager",
                "Import, back up and restore saves".into(),
            ),
            (HISTORY, "Snapshots", "Restore earlier settings".into()),
            (
                OVERLAY_PAGE,
                "Overlay & UI",
                "Performance overlay, HUD, updates".into(),
            ),
            (STEAM, "Add to Steam", steam),
            (
                DESKTOP,
                "Desktop shortcut",
                "Start the game from your desktop".into(),
            ),
            (HEAP, "NVIDIA shader heap", self.heap_line()),
            (REPORT, "Bug report", report.into()),
            (LOGS, "Open logs folder", "Launcher and game logs".into()),
            (
                LMB_FILE,
                "Open scarlett.toml",
                "All launcher settings in one file".into(),
            ),
            (
                OVERRIDES,
                "Developer overrides",
                format!("{overrides} active · edit [overrides] in scarlett.toml"),
            ),
            (
                INCLUDE_SAVE,
                "Include latest save",
                "Attach your newest save to bug reports".into(),
            ),
        ];
        for (n, (id, title, sub)) in tiles.iter().enumerate() {
            let (col, row) = ((n % 3) as f32, (n / 3) as f32);
            let r = Rect::new(x + 48. + col * 398., y + 164. + row * 118., 382., 104.);
            self.tile(p, *id, r, title, sub);
            if *id == INCLUDE_SAVE {
                let on = self.include_save;
                self.toggle(p, INCLUDE_SAVE, r.right() - 76., r.y + 18., on);
            }
        }
        let below = y + 164. + 4. * 118.;
        if self.steam.len() > 1 {
            let name = format!(
                "Steam account {} of {}",
                self.account + 1,
                self.steam.len()
            );
            self.button(p, ACCOUNT, Rect::new(x + 48., below, 300., 44.), &name, false);
        }
        self.consent(p, Rect::new(x + 446., below, 382., 46.));
        let (lp_label, lp_active) = match self.large_pages {
            large_pages::LargePageStatus::Available => ("Large Pages (2 MiB) · Active", true),
            large_pages::LargePageStatus::FilteredAdminToken => {
                ("Enable Large Pages (Admin)", false)
            }
            large_pages::LargePageStatus::NeedsPrivilege => ("Enable Large Pages (2 MiB)", false),
            large_pages::LargePageStatus::Unknown => ("Large Pages (2 MiB) · Unknown", false),
        };
        self.button(
            p,
            LARGE_PAGES,
            Rect::new(x + 844., below, 382., 46.),
            lp_label,
            lp_active,
        );
        let bench_label = if self.virage_installed {
            "Benchmarks (VIrage v0.7.3)"
        } else {
            "Benchmarks · Setup VIrage"
        };
        self.button(
            p,
            BENCHMARKS,
            Rect::new(x + 48., below + 54., 382., 44.),
            bench_label,
            false,
        );
        if let Some(path) = self.last_report.clone() {
            let t = fit(p, &format!("Last report · {}", path.display()), 580., 15.);
            label(p, &t, x + 446., below + 82., 15., SUB);
            self.button(
                p,
                REPORT_REVEAL,
                Rect::new(x + 1064., below + 54., 168., 44.),
                "Show file",
                false,
            );
        }
    }
    fn benchmarks_view(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Benchmarks · VIrage");
        let card = Rect::new(x + 48., y + 170., 1184., 136.);
        boxy(p, card, PANEL.with_alpha(235));
        let status_text = if self.virage_installed {
            format!(
                "VIrage v{} installed · 10 official tracks ready · Frame Generation forced OFF",
                benchmark::VIRAGE_VERSION
            )
        } else {
            format!(
                "VIrage v{} not installed (~6.4 MiB, SHA-256 verified from github.com/VIrage-bench/VIrage)",
                benchmark::VIRAGE_VERSION
            )
        };
        label(
            p,
            &status_text,
            card.x + 24.,
            card.y + 34.,
            15.,
            if self.virage_installed { MINT } else { AMBER },
        );
        let track = benchmark::TRACKS[self.bench_track % benchmark::TRACKS.len()];
        self.button(
            p,
            BENCH_TRACK_PREV,
            Rect::new(card.x + 24., card.y + 62., 46., 44.),
            "<",
            false,
        );
        let track_box = Rect::new(card.x + 78., card.y + 62., 320., 44.);
        p.rect(track_box, BASE.with_alpha(220), 10.);
        p.border(track_box, LINE, 1., 10., None);
        label(p, track, track_box.x + 16., track_box.y + 28., 15., WHITE);
        self.button(
            p,
            BENCH_TRACK_NEXT,
            Rect::new(card.x + 406., card.y + 62., 46., 44.),
            ">",
            false,
        );
        label(p, "Uncapped", card.x + 476., card.y + 90., 15., SUB);
        let uncapped = self.bench_uncapped;
        self.toggle(p, BENCH_UNCAPPED, card.x + 560., card.y + 68., uncapped);
        if self.virage_installed {
            self.button(
                p,
                BENCH_OPEN_DIR,
                Rect::new(card.right() - 390., card.y + 62., 160., 44.),
                "Open folder",
                false,
            );
            self.button(
                p,
                BENCH_RUN,
                Rect::new(card.right() - 216., card.y + 62., 192., 44.),
                "Run benchmark",
                true,
            );
        } else {
            self.button(
                p,
                BENCH_INSTALL,
                Rect::new(card.right() - 266., card.y + 62., 242., 44.),
                "Install VIrage v0.7.3",
                true,
            );
        }

        let mut list_y = card.bottom() + 20.;
        if let Some(cmp) = benchmark::latest_comparison(&self.bench_runs) {
            let banner = Rect::new(x + 48., list_y, 1184., 54.);
            boxy(p, banner, PANEL.with_alpha(235));
            let fps_part = cmp
                .delta_fps_pct
                .map(|d| format!("FPS {d:+.1}%"))
                .unwrap_or_else(|| "FPS —".into());
            let p95_part = cmp
                .delta_p95_ms
                .map(|d| format!("p95 {d:+.1} ms"))
                .unwrap_or_else(|| "p95 —".into());
            let vram_part = cmp
                .delta_vram_mb
                .map(|d| format!("VRAM {d:+.0} MB"))
                .unwrap_or_else(|| "VRAM —".into());
            let accent = if cmp.delta_fps_pct.unwrap_or(0.0) >= 0.0 {
                MINT
            } else {
                AMBER
            };
            label(
                p,
                &format!(
                    "Latest A vs B ({}) · {fps_part} · {p95_part} · {vram_part}",
                    cmp.track
                ),
                banner.x + 24.,
                banner.y + 33.,
                15.,
                accent,
            );
            list_y = banner.bottom() + 14.;
        }

        let table = Rect::new(x + 48., list_y, 1184., 320.);
        boxy(p, table, PANEL.with_alpha(220));
        label(
            p,
            "Recent runs (newest first)",
            table.x + 24.,
            table.y + 30.,
            15.,
            SUB,
        );
        if self.bench_runs.is_empty() {
            label(
                p,
                "No benchmark runs yet. Pick a track above and click Run benchmark.",
                table.x + 24.,
                table.y + 84.,
                15.,
                SUB,
            );
        } else {
            for (i, run) in self.bench_runs.iter().take(7).enumerate() {
                let ry = table.y + 62. + i as f32 * 36.;
                let fps = run
                    .summary
                    .as_ref()
                    .map(|s| format!("{:.1} FPS", s.fps_mean))
                    .unwrap_or_else(|| "—".into());
                let p95 = run
                    .summary
                    .as_ref()
                    .map(|s| format!("p95 {:.1} ms", s.frametime_p95_ms))
                    .unwrap_or_else(|| "—".into());
                let p99 = run
                    .summary
                    .as_ref()
                    .map(|s| format!("p99 {:.1} ms", s.frametime_p99_ms))
                    .unwrap_or_else(|| "—".into());
                let vram = run
                    .meta
                    .metrics
                    .vram_used_mb
                    .map(|v| format!("{v:.0} MB"))
                    .unwrap_or_else(|| "—".into());
                let col = match run.meta.status.as_str() {
                    "completed" => MINT,
                    "running" => CYAN,
                    _ => AMBER,
                };
                let line = format!(
                    "{}  ·  {}  ·  {}  ·  {fps}  ·  {p95}  ·  {p99}  ·  VRAM {vram}",
                    run.meta.scarlett_version, run.meta.track, run.meta.status
                );
                let fitted = fit(p, &line, table.w - 48., 14.);
                label(p, &fitted, table.x + 24., ry, 14., col);
            }
        }
    }
    fn shader(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Shader cache");
        let dir = self.cache_dir();
        let r = Rect::new(x + 48., y + 170., 1184., 92.);
        boxy(p, r, PANEL.with_alpha(235));
        let custom = !self.cfg.meta.cache_dir.trim().is_empty();
        label(
            p,
            if custom {
                "Custom folder"
            } else {
                "Default folder"
            },
            r.x + 20.,
            r.y + 32.,
            15.,
            SUB,
        );
        let t = fit(p, &dir.display().to_string(), r.w - 40., 18.);
        label(p, &t, r.x + 20., r.y + 66., 18., WHITE);
        let buttons = [
            (CACHE_PICK, "Choose folder…"),
            (CACHE_OPEN, "Open folder"),
            (CACHE_CLEAR, "Clear cache"),
            (CACHE_RESET, "Reset to default"),
        ];
        for (i, (id, text)) in buttons.iter().enumerate() {
            self.button(
                p,
                *id,
                Rect::new(x + 48. + i as f32 * 248., y + 286., 236., 50.),
                text,
                false,
            );
        }
        p.wrap(
            "Clearing the cache makes the next launch compile shaders again. The game must be closed.",
            x + 48.,
            y + 380.,
            1184.,
            ty(15.),
            SUB,
        );
        if let Some(clean) = self.cleanup.label(false) {
            let armed = self.cleanup.armed();
            self.button(
                p,
                if armed { CONFIRM_CLEAN } else { CLEAN },
                Rect::new(x + 48., y + 430., 560., 50.),
                &clean,
                armed,
            );
        } else if let Some(old) = self.old_cache() {
            let name = old
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.button(
                p,
                OLD_CACHE,
                Rect::new(x + 48., y + 430., 560., 50.),
                &format!("Delete old shader cache · {name}"),
                false,
            );
        }
    }
    fn saves(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Save manager");
        label(p, "Found save folders", x + 48., y + 190., 17., PINK);
        let sources = self.save_sources.clone();
        if sources.is_empty() {
            label(
                p,
                "No other saves found. Use Import from folder…",
                x + 48.,
                y + 230.,
                16.,
                SUB,
            );
        }
        for (i, src) in sources.iter().take(4).enumerate() {
            let r = Rect::new(x + 48., y + 204. + i as f32 * 60., 1184., 52.);
            boxy(p, r, PANEL.with_alpha(235));
            let line = format!(
                "{} · {} saves · {}",
                src.label,
                src.slot_count,
                legacy_cache::readable(src.total_bytes)
            );
            let t = fit(p, &line, 980., 16.);
            label(p, &t, r.x + 18., r.y + 32., 16., WHITE);
            self.button(
                p,
                SAVE_SOURCE + i as u32,
                Rect::new(r.right() - 150., r.y + 7., 140., 38.),
                "Import",
                false,
            );
        }
        let mid = y + 204. + sources.len().clamp(1, 4) as f32 * 60. + 16.;
        self.button(
            p,
            SAVE_BACKUP,
            Rect::new(x + 48., mid, 236., 48.),
            "Back up now",
            false,
        );
        self.button(
            p,
            SAVE_PICK,
            Rect::new(x + 296., mid, 260., 48.),
            "Import from folder…",
            false,
        );
        label(p, "Backups", x + 48., mid + 90., 17., PINK);
        let backups = self.backups.clone();
        if backups.is_empty() {
            label(p, "No backups yet", x + 48., mid + 124., 16., SUB);
        }
        for (i, dir) in backups.iter().take(4).enumerate() {
            let r = Rect::new(x + 48., mid + 104. + i as f32 * 56., 1184., 48.);
            boxy(p, r, PANEL.with_alpha(235));
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let t = fit(p, &name, 980., 15.);
            label(p, &t, r.x + 18., r.y + 30., 15., WHITE);
            self.button(
                p,
                BACKUP + i as u32,
                Rect::new(r.right() - 150., r.y + 6., 140., 36.),
                "Restore",
                false,
            );
        }
    }
    fn history(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Snapshots");
        let rows: Vec<_> = self
            .snapshots
            .iter()
            .skip(self.offset)
            .take(PAGE_SIZE)
            .cloned()
            .collect();
        if rows.is_empty() {
            label(p, "No saved settings yet", x + 48., y + 200., 17., SUB);
        }
        for (i, snap) in rows.iter().enumerate() {
            let r = Rect::new(x + 48., y + 168. + i as f32 * 70., 1184., 60.);
            boxy(p, r, PANEL.with_alpha(235));
            let pin = if snap.pinned { "★ " } else { "" };
            label(
                p,
                &format!("{pin}{}", snap.display_time),
                r.x + 18.,
                r.y + 26.,
                15.,
                CYAN,
            );
            let summary = if snap.summary.is_empty() {
                "Settings saved"
            } else {
                snap.summary.as_str()
            };
            let t = fit(p, summary, 980., 15.);
            label(p, &t, r.x + 18., r.y + 48., 15., WHITE);
            self.button(
                p,
                RESTORE + i as u32,
                Rect::new(r.right() - 150., r.y + 10., 140., 40.),
                "Restore",
                false,
            );
        }
        if self.offset > 0 {
            self.button(p, PREV, Rect::new(x + 48., y + 668., 160., 44.), "Newer", false);
        }
        if self.offset + PAGE_SIZE < self.snapshots.len() {
            self.button(
                p,
                MORE,
                Rect::new(x + 1072., y + 668., 160., 44.),
                "Older",
                false,
            );
        }
    }
    fn launching_view(&mut self, p: &mut Painter, x: f32, y: f32) {
        let r = Rect::new(x + 290., y + 210., 700., 340.);
        boxy(p, r, PANEL.with_alpha(240));
        let running = self.launch.as_ref().is_some_and(|l| {
            l.progress
                .as_ref()
                .is_some_and(|pr| pr.phase == "window_ready")
        });
        let (title, phase, fraction, message, accent, note, btn_label) = if running {
            (
                "Game is running",
                "Active session".to_string(),
                Some(1.),
                "Project Scarlett is active in the game window.".to_string(),
                MINT,
                "The launcher minimizes automatically when the game starts and restores when you quit.",
                "Stop game",
            )
        } else {
            let (phase, fraction, message) = match &self.launch {
                Some(l) => (
                    l.phase(),
                    l.fraction(),
                    l.progress
                        .as_ref()
                        .map(|p| p.message.clone())
                        .unwrap_or_default(),
                ),
                None => ("Finishing".into(), Some(1.), String::new()),
            };
            (
                "Starting the game",
                phase,
                fraction,
                message,
                CYAN,
                "The launcher minimizes when the game window opens and comes back when you quit.",
                "Cancel",
            )
        };
        label(p, title, r.x + 40., r.y + 64., 30., WHITE);
        label(p, &phase, r.x + 40., r.y + 118., 19., accent);
        let bar = Rect::new(r.x + 40., r.y + 150., r.w - 80., 12.);
        p.rect(bar, LINE, 6.);
        match fraction {
            Some(f) => p.rect(
                Rect::new(bar.x, bar.y, (bar.w * f).max(12.), 12.),
                accent,
                6.,
            ),
            None => {
                let t = if self.reduced() {
                    0.35
                } else {
                    self.animate = true;
                    (self.now() * 0.6).fract() as f32
                };
                let w = bar.w * 0.25;
                p.rect(Rect::new(bar.x + (bar.w - w) * t, bar.y, w, 12.), accent, 6.);
            }
        }
        if let Some(f) = fraction {
            p.text_right(
                &format!("{:.0}%", f * 100.),
                bar.right(),
                r.y + 196.,
                ty(16.),
                SUB,
                true,
            );
        }
        let m = fit(p, &message, r.w - 160., 16.);
        label(p, &m, r.x + 40., r.y + 196., 16., SUB);
        p.wrap(note, r.x + 40., r.y + 240., r.w - 80., ty(14.), SUB);
        self.button(
            p,
            CANCEL,
            Rect::new(r.right() - 200., r.bottom() - 70., 160., 48.),
            btn_label,
            false,
        );
    }
    fn crash_view(&mut self, p: &mut Painter, x: f32, y: f32) {
        let Some(diag) = self.crash.clone() else {
            return;
        };
        label(p, "The game closed unexpectedly", x + 48., y + 134., 17., PINK);
        let t = fit(p, &diag.title, 1184., 32.);
        label(p, &t, x + 48., y + 180., 32., WHITE);
        label(
            p,
            &format!("Exit code {}", diag.code_hex),
            x + 48.,
            y + 214.,
            16.,
            SUB,
        );
        let bottom = p.wrap(&diag.summary, x + 48., y + 254., 1184., ty(16.), WHITE);
        let mut top = bottom + 30.;
        if !diag.faulting_pipelines.is_empty() {
            label(p, "Shaders in flight", x + 48., top, 15., AMBER);
            let mut shown = diag
                .faulting_pipelines
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join("  ");
            if diag.faulting_pipelines.len() > 4 {
                shown.push_str(&format!("  +{} more", diag.faulting_pipelines.len() - 4));
            }
            p.text(&shown, x + 48., top + 26., ty(15.), WHITE, true);
            top += 56.;
        }
        let fixes = self.crash_fixes();
        for (i, fix) in fixes.iter().enumerate() {
            let (col, row) = ((i % 3) as f32, (i / 3) as f32);
            let r = Rect::new(x + 48. + col * 398., top + row * 62., 382., 50.);
            self.button(p, CRASH + i as u32, r, fix.label(), fix.recommended(&diag));
        }
    }
}
