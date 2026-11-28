//! Pure self-drawn Windows 11 Fluent Design Settings window (Schedule + Shortcuts).
//! Uses the same SDF anti-aliased software rasteriser (`crate::gfx::Canvas`) as
//! the brightness flyout, with zero legacy Win32 child controls and automatic
//! Light / Dark / Accent theme matching.

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::gfx::Canvas;
use crate::i18n::{is_zh, tr};
use crate::schedule::{Rule, Schedule, FADE_OPTIONS};
use crate::shortcuts::{
    describe, Hotkeys, HOTKEYF_ALT, HOTKEYF_CONTROL, HOTKEYF_EXT, HOTKEYF_SHIFT,
    POPUP_NEVER, STEPS,
};
use crate::sun::SunTimes;
use crate::{colorref, Theme};

/// Posted by the unified settings window to its owner; `wParam` is 1 for Save.
pub const WM_SETTINGS: u32 = WM_APP + 4;
const WM_SUN_RESULT: u32 = WM_APP + 10;

const CLASS: PCWSTR = w!("AutoLumi.Settings");
const WM_MOUSELEAVE: u32 = 0x02A3;
const MAX_RULES: usize = 6;

fn fade_label(secs: u32) -> String {
    if secs == 0 {
        tr("即时", "Instant").to_string()
    } else if is_zh() {
        format!("{secs}秒")
    } else {
        format!("{secs}s")
    }
}

fn popup_short_label(i: usize) -> &'static str {
    match i {
        0 => tr("始终", "Always"),
        1 => tr("游戏时隐藏", "Not in games"),
        _ => tr("从不", "Never"),
    }
}

// Logical dimensions in DIPs.
const WIN_W: f32 = 468.0;
const PAD: f32 = 16.0;
const CARD_W: f32 = WIN_W - PAD * 2.0;
const CARD_R: f32 = 8.0;
const CARD_PAD: f32 = 16.0;
const RULE_ROW_H: f32 = 38.0;
const HK_ROW_H: f32 = 40.0;

#[derive(Clone, Copy)]
struct RectF {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl RectF {
    const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    fn w(&self) -> f32 {
        self.x1 - self.x0
    }

    fn cy(&self) -> f32 {
        (self.y0 + self.y1) * 0.5
    }

    fn to_gdi(&self, s: f32) -> RECT {
        RECT {
            left: (self.x0 * s).round() as i32,
            top: (self.y0 * s).round() as i32,
            right: (self.x1 * s).round() as i32,
            bottom: (self.y1 * s).round() as i32,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    card: u32,
    card_border: u32,
    divider: u32,
    ctrl_bg: u32,
    ctrl_hover: u32,
    ctrl_pressed: u32,
    ctrl_border: u32,
    well: u32,
    seg_active: u32,
    seg_active_border: u32,
    text: u32,
    sub: u32,
    muted: u32,
    track: u32,
    thumb: u32,
    thumb_edge: u32,
    accent: u32,
    accent_hover: u32,
    accent_pressed: u32,
    accent_text: u32,
    danger: u32,
    danger_bg: u32,
    danger_border: u32,
    toggle_off_border: u32,
    toggle_off_knob: u32,
}

impl Palette {
    fn from_theme(t: &Theme) -> Self {
        let accent = t.accent;
        let accent_hover = shade_rgb(accent, if t.dark { -0.08 } else { 0.08 });
        let accent_pressed = shade_rgb(accent, if t.dark { -0.16 } else { 0.16 });
        let accent_text = if luma(accent) >= 155.0 { 0x111111 } else { 0xFFFFFF };

        if t.dark {
            Self {
                bg: 0x202020,
                card: 0x2B2B2B,
                card_border: 0x3A3A3A,
                divider: 0x363636,
                ctrl_bg: 0x333333,
                ctrl_hover: 0x3D3D3D,
                ctrl_pressed: 0x2F2F2F,
                ctrl_border: 0x484848,
                well: 0x222222,
                seg_active: 0x3B3B3B,
                seg_active_border: 0x525252,
                text: 0xFFFFFF,
                sub: 0xCCCCCC,
                muted: 0x8E8E8E,
                track: 0x5A5A5A,
                thumb: 0x454545,
                thumb_edge: 0x5E5E5E,
                accent,
                accent_hover,
                accent_pressed,
                accent_text,
                danger: 0xFF99A4,
                danger_bg: 0x442726,
                danger_border: 0x6B3836,
                toggle_off_border: 0x9A9A9A,
                toggle_off_knob: 0xCFCFCF,
            }
        } else {
            Self {
                bg: 0xF3F3F3,
                card: 0xFFFFFF,
                card_border: 0xE5E5E5,
                divider: 0xEFEFEF,
                ctrl_bg: 0xFBFBFB,
                ctrl_hover: 0xF4F4F4,
                ctrl_pressed: 0xEAEAEA,
                ctrl_border: 0xDCDCDC,
                well: 0xECECEC,
                seg_active: 0xFFFFFF,
                seg_active_border: 0xDCDCDC,
                text: 0x1A1A1A,
                sub: 0x5F5F5F,
                muted: 0x8A8A8A,
                track: 0xBDBDBD,
                thumb: 0xFFFFFF,
                thumb_edge: 0xD2D2D2,
                accent,
                accent_hover,
                accent_pressed,
                accent_text,
                danger: 0xC42B1C,
                danger_bg: 0xFDE7E9,
                danger_border: 0xF2B8BD,
                toggle_off_border: 0x8A8A8A,
                toggle_off_knob: 0x5F5F5F,
            }
        }
    }
}

fn luma(rgb: u32) -> f32 {
    let r = ((rgb >> 16) & 0xFF) as f32;
    let g = ((rgb >> 8) & 0xFF) as f32;
    let b = (rgb & 0xFF) as f32;
    0.299 * r + 0.587 * g + 0.114 * b
}

fn shade_rgb(rgb: u32, delta: f32) -> u32 {
    let f = |shift: u32| {
        let c = ((rgb >> shift) & 0xFF) as f32;
        let out = if delta >= 0.0 {
            c * (1.0 - delta)
        } else {
            c + (255.0 - c) * (-delta)
        };
        (out.clamp(0.0, 255.0).round() as u32) << shift
    };
    f(16) | f(8) | f(0)
}

fn mix_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        ((ca + (cb - ca) * t).clamp(0.0, 255.0).round() as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    None,
    SchedToggle,
    RuleHour(usize),
    RuleMin(usize),
    RuleSlider(usize),
    RuleDelete(usize),
    AddRule,
    SunTimes,
    Fade(usize),
    HotkeyUp,
    HotkeyUpClear,
    HotkeyDown,
    HotkeyDownClear,
    Step(usize),
    Popup(usize),
    Save,
    Cancel,
}

#[derive(Clone, PartialEq, Eq)]
enum Focus {
    None,
    RuleHour(usize, String),
    RuleMin(usize, String),
    HotkeyUp,
    HotkeyDown,
}

struct RuleGeo {
    hour: RectF,
    colon: RectF,
    min: RectF,
    sun_cx: f32,
    slider: RectF,
    val: RectF,
    del: RectF,
    cy: f32,
}

struct Layout {
    total_h: f32,
    card1: RectF,
    card1_div_y: f32,
    toggle: RectF,
    toggle_label: RectF,
    rules: Vec<RuleGeo>,
    empty_rules: Option<RectF>,
    add_btn: Option<RectF>,
    sun_btn: RectF,
    add_hint: RectF,
    card1_fade_div_y: f32,
    fade_well: RectF,
    fades: [RectF; 5],
    card2: RectF,
    card2_div_y: f32,
    hk_up: RectF,
    hk_up_clear: RectF,
    hk_down: RectF,
    hk_down_clear: RectF,
    step_well: RectF,
    steps: [RectF; 5],
    popup_well: RectF,
    popups: [RectF; 3],
    error_box: Option<RectF>,
    btn_cancel: RectF,
    btn_save: RectF,
}

impl Layout {
    fn compute(rule_count: usize, has_error: bool) -> Self {
        let cx0 = PAD;
        let cx1 = WIN_W - PAD;
        let inner_x0 = cx0 + CARD_PAD;
        let inner_x1 = cx1 - CARD_PAD;

        // ---- Card 1: Schedule ----
        let c1_y0 = 14.0;
        let c1_div_y = c1_y0 + 54.0;
        let toggle = RectF::new(inner_x1 - 40.0, c1_y0 + 17.0, inner_x1, c1_y0 + 37.0);
        let toggle_label = RectF::new(toggle.x0 - 34.0, c1_y0 + 17.0, toggle.x0 - 8.0, c1_y0 + 37.0);

        let mut y = c1_div_y + 10.0;
        let mut rules = Vec::with_capacity(rule_count);
        let empty_rules = if rule_count == 0 {
            let r = RectF::new(inner_x0, y, inner_x1, y + 32.0);
            y += 36.0;
            Some(r)
        } else {
            for _ in 0..rule_count {
                let cy = y + RULE_ROW_H * 0.5;
                let hour = RectF::new(inner_x0, cy - 13.0, inner_x0 + 36.0, cy + 13.0);
                let colon = RectF::new(hour.x1, cy - 13.0, hour.x1 + 12.0, cy + 13.0);
                let min = RectF::new(colon.x1, cy - 13.0, colon.x1 + 36.0, cy + 13.0);
                let sun_cx = min.x1 + 22.0;
                let del = RectF::new(inner_x1 - 26.0, cy - 13.0, inner_x1, cy + 13.0);
                let val = RectF::new(del.x0 - 42.0, cy - 12.0, del.x0 - 6.0, cy + 12.0);
                let slider = RectF::new(sun_cx + 16.0, cy - 12.0, val.x0 - 8.0, cy + 12.0);
                rules.push(RuleGeo { hour, colon, min, sun_cx, slider, val, del, cy });
                y += RULE_ROW_H;
            }
            None
        };

        let add_row_y = y + 4.0;
        let add_w = if is_zh() { 102.0 } else { 96.0 };
        let sun_w = if is_zh() { 104.0 } else { 104.0 };
        let (add_btn, sun_x0) = if rule_count < MAX_RULES {
            (Some(RectF::new(inner_x0, add_row_y, inner_x0 + add_w, add_row_y + 28.0)), inner_x0 + add_w + 8.0)
        } else {
            (None, inner_x0)
        };
        let sun_btn = RectF::new(sun_x0, add_row_y, sun_x0 + sun_w, add_row_y + 28.0);
        let add_hint = RectF::new(sun_btn.x1 + 8.0, add_row_y, inner_x1, add_row_y + 28.0);
        let card1_fade_div_y = add_row_y + 28.0 + 12.0;
        let fade_cy = card1_fade_div_y + 26.0;
        let ctrl_x0 = inner_x1 - 230.0;
        let ctrl_x1 = inner_x1;
        let fade_well = RectF::new(ctrl_x0, fade_cy - 15.0, ctrl_x1, fade_cy + 15.0);
        let fade_inner_w = (fade_well.w() - 6.0) / 5.0;
        let mut fades = [RectF::new(0.0, 0.0, 0.0, 0.0); 5];
        for (i, slot) in fades.iter_mut().enumerate() {
            let fx0 = fade_well.x0 + 3.0 + fade_inner_w * i as f32;
            *slot = RectF::new(fx0, fade_well.y0 + 3.0, fx0 + fade_inner_w, fade_well.y1 - 3.0);
        }
        let c1_y1 = fade_cy + 25.0;
        let card1 = RectF::new(cx0, c1_y0, cx1, c1_y1);

        // ---- Card 2: Shortcuts ----
        let c2_y0 = c1_y1 + 12.0;
        let c2_div_y = c2_y0 + 44.0;

        let row0_cy = c2_div_y + 10.0 + HK_ROW_H * 0.5;
        let hk_up = RectF::new(ctrl_x0, row0_cy - 14.0, ctrl_x1, row0_cy + 14.0);
        let hk_up_clear = RectF::new(ctrl_x1 - 26.0, row0_cy - 11.0, ctrl_x1 - 4.0, row0_cy + 11.0);

        let row1_cy = row0_cy + HK_ROW_H;
        let hk_down = RectF::new(ctrl_x0, row1_cy - 14.0, ctrl_x1, row1_cy + 14.0);
        let hk_down_clear = RectF::new(ctrl_x1 - 26.0, row1_cy - 11.0, ctrl_x1 - 4.0, row1_cy + 11.0);

        let row2_cy = row1_cy + HK_ROW_H;
        let step_well = RectF::new(ctrl_x0, row2_cy - 15.0, ctrl_x1, row2_cy + 15.0);
        let step_inner_w = (step_well.w() - 6.0) / 5.0;
        let mut steps = [RectF::new(0.0, 0.0, 0.0, 0.0); 5];
        for (i, slot) in steps.iter_mut().enumerate() {
            let sx0 = step_well.x0 + 3.0 + step_inner_w * i as f32;
            *slot = RectF::new(sx0, step_well.y0 + 3.0, sx0 + step_inner_w, step_well.y1 - 3.0);
        }

        let row3_cy = row2_cy + HK_ROW_H;
        let popup_well = RectF::new(ctrl_x0, row3_cy - 15.0, ctrl_x1, row3_cy + 15.0);
        let weights = [0.27f32, 0.46, 0.27];
        let mut popups = [RectF::new(0.0, 0.0, 0.0, 0.0); 3];
        let mut px = popup_well.x0 + 3.0;
        let avail = popup_well.w() - 6.0;
        for i in 0..3 {
            let pw = avail * weights[i];
            popups[i] = RectF::new(px, popup_well.y0 + 3.0, px + pw, popup_well.y1 - 3.0);
            px += pw;
        }

        let c2_y1 = row3_cy + HK_ROW_H * 0.5 + 10.0;
        let card2 = RectF::new(cx0, c2_y0, cx1, c2_y1);

        // ---- Optional inline error banner ----
        let mut footer_y = c2_y1 + 14.0;
        let error_box = if has_error {
            let eb = RectF::new(cx0, footer_y, cx1, footer_y + 34.0);
            footer_y += 46.0;
            Some(eb)
        } else {
            None
        };

        // ---- Footer buttons ----
        let btn_save = RectF::new(cx1 - 88.0, footer_y, cx1, footer_y + 32.0);
        let btn_cancel = RectF::new(btn_save.x0 - 10.0 - 88.0, footer_y, btn_save.x0 - 10.0, footer_y + 32.0);
        let total_h = footer_y + 32.0 + 16.0;

        Self {
            total_h,
            card1,
            card1_div_y: c1_div_y,
            toggle,
            toggle_label,
            rules,
            empty_rules,
            add_btn,
            sun_btn,
            add_hint,
            card1_fade_div_y,
            fade_well,
            fades,
            card2,
            card2_div_y: c2_div_y,
            hk_up,
            hk_up_clear,
            hk_down,
            hk_down_clear,
            step_well,
            steps,
            popup_well,
            popups,
            error_box,
            btn_cancel,
            btn_save,
        }
    }
}

struct Fonts {
    dpi: u32,
    title: HFONT,
    body: HFONT,
    small: HFONT,
    bold_sm: HFONT,
}

impl Fonts {
    fn new(dpi: u32, face: PCWSTR) -> Self {
        let s = |v: f32| (v * dpi as f32 / 96.0).round() as i32;
        Self {
            dpi,
            title: make_font(s(14.5), FW_SEMIBOLD.0 as i32, face),
            body: make_font(s(13.0), FW_NORMAL.0 as i32, face),
            small: make_font(s(11.5), FW_NORMAL.0 as i32, face),
            bold_sm: make_font(s(12.5), FW_SEMIBOLD.0 as i32, face),
        }
    }

    fn destroy(&self) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(self.title.0));
            let _ = DeleteObject(HGDIOBJ(self.body.0));
            let _ = DeleteObject(HGDIOBJ(self.small.0));
            let _ = DeleteObject(HGDIOBJ(self.bold_sm.0));
        }
    }
}

fn make_font(px: i32, weight: i32, face: PCWSTR) -> HFONT {
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            0,
            face,
        )
    }
}

struct Banner {
    is_error: bool,
    text: String,
}

struct WinState {
    owner: HWND,
    hwnd: HWND,
    dpi: u32,
    face: PCWSTR,
    theme: Theme,
    pal: Palette,
    fonts: Fonts,
    sched_enabled: bool,
    rules: Vec<Rule>,
    fade_secs: u32,
    hk_up: u32,
    hk_down: u32,
    step: u32,
    popup: u32,
    hover: Hit,
    pressed: Hit,
    drag_rule: Option<usize>,
    focus: Focus,
    banner: Option<Banner>,
    sun_loading: bool,
    tracking: bool,
}

impl WinState {
    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }

    fn layout(&self) -> Layout {
        Layout::compute(self.rules.len(), self.banner.is_some())
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }

    fn clear_banner(&mut self) {
        if self.banner.take().is_some() {
            self.resize_to_fit();
        }
    }

    fn set_banner(&mut self, is_error: bool, msg: String) {
        self.banner = Some(Banner { is_error, text: msg });
        self.resize_to_fit();
        self.invalidate();
    }

    fn start_sun_detect(&mut self) {
        if self.sun_loading {
            return;
        }
        self.sun_loading = true;
        self.clear_banner();
        self.invalidate();
        let hwnd_raw = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = crate::sun::detect_today();
            let boxed = Box::into_raw(Box::new(result));
            unsafe {
                let target = HWND(hwnd_raw as *mut c_void);
                if IsWindow(target).as_bool() {
                    if PostMessageW(target, WM_SUN_RESULT, WPARAM(0), LPARAM(boxed as isize)).is_err() {
                        let _ = Box::from_raw(boxed);
                    }
                } else {
                    let _ = Box::from_raw(boxed);
                }
            }
        });
    }

    fn apply_sun_times(&mut self, sun: SunTimes) {
        self.sun_loading = false;
        self.commit_time_focus();
        self.sched_enabled = true;

        if self.rules.len() >= 2 {
            self.rules.sort_by_key(|r| r.minutes);
            self.rules[0].minutes = sun.sunrise;
            let last = self.rules.len() - 1;
            self.rules[last].minutes = sun.sunset;
            self.rules.sort_by_key(|r| r.minutes);
        } else {
            let day_b = self.rules.first().map(|r| r.brightness).unwrap_or(80);
            self.rules = vec![
                Rule { minutes: sun.sunrise, brightness: day_b },
                Rule { minutes: sun.sunset, brightness: 30 },
            ];
        }

        let sr = format!("{:02}:{:02}", sun.sunrise / 60, sun.sunrise % 60);
        let ss = format!("{:02}:{:02}", sun.sunset / 60, sun.sunset % 60);
        let msg = if is_zh() {
            if sun.estimated {
                format!("离线模式：已按系统时区估算日出 {sr} · 日落 {ss}")
            } else if let Some(city) = sun.city {
                format!("已更新当地日出 {sr} · 日落 {ss}（{city}）")
            } else {
                format!("已更新当地日出 {sr} · 日落 {ss}")
            }
        } else if sun.estimated {
            format!("Offline fallback: estimated sunrise {sr} · sunset {ss}")
        } else if let Some(city) = sun.city {
            format!("Updated sunrise {sr} · sunset {ss} ({city})")
        } else {
            format!("Updated sunrise {sr} · sunset {ss}")
        };
        self.set_banner(false, msg);
    }

    fn resize_to_fit(&self) {
        let lay = self.layout();
        let s = self.scale();
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: (WIN_W * s).round() as i32,
            bottom: (lay.total_h * s).round() as i32,
        };
        unsafe {
            let _ = AdjustWindowRectExForDpi(&mut rc, style, false, WINDOW_EX_STYLE(0), self.dpi);
            let _ = SetWindowPos(
                self.hwnd,
                HWND::default(),
                0,
                0,
                rc.right - rc.left,
                rc.bottom - rc.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn hit_test(&self, lx: f32, ly: f32) -> Hit {
        let lay = self.layout();
        if lay.toggle.contains(lx, ly) || lay.toggle_label.contains(lx, ly) {
            return Hit::SchedToggle;
        }
        for (i, rg) in lay.rules.iter().enumerate() {
            if rg.hour.contains(lx, ly) {
                return Hit::RuleHour(i);
            }
            if rg.min.contains(lx, ly) {
                return Hit::RuleMin(i);
            }
            if rg.slider.contains(lx, ly) {
                return Hit::RuleSlider(i);
            }
            if rg.del.contains(lx, ly) {
                return Hit::RuleDelete(i);
            }
        }
        if let Some(add) = lay.add_btn {
            if add.contains(lx, ly) {
                return Hit::AddRule;
            }
        }
        if lay.sun_btn.contains(lx, ly) {
            return Hit::SunTimes;
        }
        for (i, r) in lay.fades.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Fade(i);
            }
        }
        if self.hk_up != 0 && lay.hk_up_clear.contains(lx, ly) {
            return Hit::HotkeyUpClear;
        }
        if lay.hk_up.contains(lx, ly) {
            return Hit::HotkeyUp;
        }
        if self.hk_down != 0 && lay.hk_down_clear.contains(lx, ly) {
            return Hit::HotkeyDownClear;
        }
        if lay.hk_down.contains(lx, ly) {
            return Hit::HotkeyDown;
        }
        for (i, r) in lay.steps.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Step(i);
            }
        }
        for (i, r) in lay.popups.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Popup(i);
            }
        }
        if lay.btn_save.contains(lx, ly) {
            return Hit::Save;
        }
        if lay.btn_cancel.contains(lx, ly) {
            return Hit::Cancel;
        }
        Hit::None
    }

    fn set_rule_brightness_from_x(&mut self, i: usize, lx: f32) {
        let lay = self.layout();
        let Some(rg) = lay.rules.get(i) else { return };
        let t = ((lx - rg.slider.x0) / rg.slider.w()).clamp(0.0, 1.0);
        let v = (t * 100.0).round() as u32;
        if let Some(r) = self.rules.get_mut(i) {
            if r.brightness != v {
                r.brightness = v;
                self.invalidate();
            }
        }
    }

    fn commit_time_focus(&mut self) {
        let prev = std::mem::replace(&mut self.focus, Focus::None);
        match prev {
            Focus::RuleHour(i, buf) => {
                if let (Some(r), Ok(h)) = (self.rules.get_mut(i), buf.parse::<u16>()) {
                    let h = h.min(23);
                    r.minutes = h * 60 + (r.minutes % 60);
                }
            }
            Focus::RuleMin(i, buf) => {
                if let (Some(r), Ok(m)) = (self.rules.get_mut(i), buf.parse::<u16>()) {
                    let m = m.min(59);
                    r.minutes = (r.minutes / 60) * 60 + m;
                }
            }
            _ => {}
        }
    }

    fn add_rule(&mut self) {
        if self.rules.len() >= MAX_RULES {
            return;
        }
        let next_min = match self.rules.last() {
            Some(last) => ((last.minutes + 120) % 1440) / 30 * 30,
            None => 8 * 60,
        };
        let next_val = if self.rules.is_empty() { 80 } else { 50 };
        self.rules.push(Rule {
            minutes: next_min,
            brightness: next_val,
        });
        self.clear_banner();
        self.resize_to_fit();
        self.invalidate();
    }

    fn delete_rule(&mut self, idx: usize) {
        if idx < self.rules.len() {
            self.commit_time_focus();
            self.rules.remove(idx);
            self.clear_banner();
            self.resize_to_fit();
            self.invalidate();
        }
    }

    fn build_result(&mut self) -> std::result::Result<(Hotkeys, Schedule), String> {
        self.commit_time_focus();
        let mut rules = self.rules.clone();
        rules.sort_by_key(|r| r.minutes);
        // Deduplicate identical times (keep the last one).
        let mut dedup: Vec<Rule> = Vec::with_capacity(rules.len());
        for r in rules {
            if let Some(last) = dedup.last_mut() {
                if last.minutes == r.minutes {
                    last.brightness = r.brightness;
                    continue;
                }
            }
            dedup.push(r);
        }
        if self.sched_enabled && dedup.is_empty() {
            return Err(tr(
                "启用定时调节时，请至少添加一条定时规则。",
                "Add at least one schedule rule before enabling.",
            )
            .into());
        }
        let sched = Schedule {
            enabled: self.sched_enabled,
            rules: dedup,
            fade_secs: self.fade_secs,
        };
        let hk = Hotkeys {
            up: self.hk_up,
            down: self.hk_down,
            step: self.step,
            popup: self.popup.min(POPUP_NEVER),
        };
        Ok((hk, sched))
    }

    fn post_done(&self, save: bool) {
        unsafe {
            let _ = PostMessageW(self.owner, WM_SETTINGS, WPARAM(if save { 1 } else { 0 }), LPARAM(0));
        }
    }

    // ---- Painting -----------------------------------------------------------

    fn paint(&mut self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut rc);
            let (w, h) = (rc.right, rc.bottom);
            if w > 0 && h > 0 {
                let mdc = CreateCompatibleDC(hdc);
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits = std::ptr::null_mut();
                if let Ok(bmp) = CreateDIBSection(mdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
                    let old = SelectObject(mdc, HGDIOBJ(bmp.0));
                    let px = std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize);
                    let lay = self.layout();
                    self.draw_shapes(&mut Canvas { w, h, px }, &lay);
                    self.draw_texts(mdc, &lay);
                    let _ = BitBlt(hdc, 0, 0, w, h, mdc, 0, 0, SRCCOPY);
                    SelectObject(mdc, old);
                    let _ = DeleteObject(HGDIOBJ(bmp.0));
                }
                let _ = DeleteDC(mdc);
            }
            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    fn draw_shapes(&self, cv: &mut Canvas, lay: &Layout) {
        let p = &self.pal;
        let s = self.scale();
        let px = |v: f32| v * s;
        let stroke = (1.0 * s).max(1.0);

        cv.clear(p.bg);

        // ---- Card 1 ----
        cv.rrect_stroke(
            px(lay.card1.x0),
            px(lay.card1.y0),
            px(lay.card1.x1),
            px(lay.card1.y1),
            px(CARD_R),
            stroke,
            p.card,
            p.card_border,
        );
        cv.hline(
            px(lay.card1.x0 + 1.0).round() as i32,
            px(lay.card1.x1 - 1.0).round() as i32,
            px(lay.card1_div_y).round() as i32,
            p.divider,
        );

        // Toggle switch
        let tog = lay.toggle;
        let tog_r = px(10.0);
        if self.sched_enabled {
            let fill = if self.pressed == Hit::SchedToggle {
                p.accent_pressed
            } else if self.hover == Hit::SchedToggle {
                p.accent_hover
            } else {
                p.accent
            };
            cv.rrect(px(tog.x0), px(tog.y0), px(tog.x1), px(tog.y1), tog_r, fill);
            let knob_r = if self.hover == Hit::SchedToggle { 6.5 } else { 6.0 };
            cv.circle(px(tog.x1 - 10.0), px(tog.cy()), px(knob_r), p.accent_text);
        } else {
            let fill = if self.hover == Hit::SchedToggle { p.ctrl_hover } else { p.card };
            cv.rrect_stroke(
                px(tog.x0),
                px(tog.y0),
                px(tog.x1),
                px(tog.y1),
                tog_r,
                (1.25 * s).max(1.0),
                fill,
                p.toggle_off_border,
            );
            let knob_r = if self.hover == Hit::SchedToggle { 6.5 } else { 5.5 };
            cv.circle(px(tog.x0 + 10.0), px(tog.cy()), px(knob_r), p.toggle_off_knob);
        }

        // Schedule rule rows
        let dim_t = if self.sched_enabled { 0.0 } else { 0.45 };
        for (i, rg) in lay.rules.iter().enumerate() {
            let rule = self.rules[i];

            // Hour & Minute pills
            for (is_hour, rect, hit_kind) in [
                (true, rg.hour, Hit::RuleHour(i)),
                (false, rg.min, Hit::RuleMin(i)),
            ] {
                let focused = match &self.focus {
                    Focus::RuleHour(idx, _) => is_hour && *idx == i,
                    Focus::RuleMin(idx, _) => !is_hour && *idx == i,
                    _ => false,
                };
                let fill = if focused {
                    p.card
                } else if self.hover == hit_kind {
                    p.ctrl_hover
                } else {
                    p.ctrl_bg
                };
                let border = if focused { p.accent } else { p.ctrl_border };
                let sw = if focused { (1.8 * s).max(1.5) } else { stroke };
                cv.rrect_stroke(px(rect.x0), px(rect.y0), px(rect.x1), px(rect.y1), px(5.0), sw, fill, border);
            }

            // Sun icon
            let v = rule.brightness as f32 / 100.0;
            let sun_col = mix_rgb(p.sub, p.card, dim_t);
            cv.sun(px(rg.sun_cx), px(rg.cy), px(15.0), v, sun_col);

            // Mini Fluent slider (same visual language as the popup)
            let sx0 = px(rg.slider.x0);
            let sx1 = px(rg.slider.x1);
            let scy = px(rg.cy);
            let tx = sx0 + (sx1 - sx0) * v;
            let (ty0, ty1) = (scy - px(2.0), scy + px(2.0));
            let track_col = mix_rgb(p.track, p.card, dim_t);
            let fill_col = mix_rgb(p.accent, p.track, dim_t);
            cv.rrect(sx0, ty0, sx1, ty1, px(2.0), track_col);
            cv.rrect(sx0, ty0, tx, ty1, px(2.0), fill_col);

            let active = self.drag_rule == Some(i);
            let hovered = self.hover == Hit::RuleSlider(i);
            cv.circle(tx, scy, px(8.0), p.thumb_edge);
            cv.circle(tx, scy, px(7.0), p.thumb);
            let inner = if active { 3.8 } else if hovered { 5.2 } else { 4.5 };
            cv.circle(tx, scy, px(inner), fill_col);

            // Delete button
            let del_hover = self.hover == Hit::RuleDelete(i);
            if del_hover {
                cv.rrect(px(rg.del.x0), px(rg.del.y0), px(rg.del.x1), px(rg.del.y1), px(5.0), p.danger_bg);
            }
            let x_col = if del_hover { p.danger } else { p.muted };
            let cx = px((rg.del.x0 + rg.del.x1) * 0.5);
            let cy = px(rg.del.cy());
            let d = px(4.0);
            let lw = (0.85 * s).max(0.8);
            cv.line(cx - d, cy - d, cx + d, cy + d, lw, x_col);
            cv.line(cx + d, cy - d, cx - d, cy + d, lw, x_col);
        }

        // Add rule button
        if let Some(ab) = lay.add_btn {
            let fill = if self.pressed == Hit::AddRule {
                p.ctrl_pressed
            } else if self.hover == Hit::AddRule {
                p.ctrl_hover
            } else {
                p.ctrl_bg
            };
            cv.rrect_stroke(px(ab.x0), px(ab.y0), px(ab.x1), px(ab.y1), px(6.0), stroke, fill, p.ctrl_border);
            // "+" glyph
            let cx = px(ab.x0 + 15.0);
            let cy = px(ab.cy());
            let d = px(4.0);
            let lw = (0.85 * s).max(0.8);
            cv.line(cx - d, cy, cx + d, cy, lw, p.accent);
            cv.line(cx, cy - d, cx, cy + d, lw, p.accent);
        }

        // Auto sunrise/sunset button
        let sb = lay.sun_btn;
        let sun_fill = if self.sun_loading {
            p.ctrl_pressed
        } else if self.pressed == Hit::SunTimes {
            p.ctrl_pressed
        } else if self.hover == Hit::SunTimes {
            p.ctrl_hover
        } else {
            p.ctrl_bg
        };
        cv.rrect_stroke(px(sb.x0), px(sb.y0), px(sb.x1), px(sb.y1), px(6.0), stroke, sun_fill, p.ctrl_border);
        cv.sun(px(sb.x0 + 16.0), px(sb.cy()), px(13.0), if self.sun_loading { 0.35 } else { 0.85 }, p.accent);

        // Card 1 bottom divider + Fade transition segmented control
        cv.hline(
            px(lay.card1.x0 + 1.0).round() as i32,
            px(lay.card1.x1 - 1.0).round() as i32,
            px(lay.card1_fade_div_y).round() as i32,
            p.divider,
        );
        cv.rrect(
            px(lay.fade_well.x0),
            px(lay.fade_well.y0),
            px(lay.fade_well.x1),
            px(lay.fade_well.y1),
            px(6.0),
            p.well,
        );
        for (i, r) in lay.fades.iter().enumerate() {
            let selected = FADE_OPTIONS[i] == self.fade_secs;
            if selected {
                cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), stroke, p.seg_active, p.seg_active_border);
            } else if self.hover == Hit::Fade(i) {
                cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), mix_rgb(p.well, p.seg_active, 0.5));
            }
        }

        // ---- Card 2: Shortcuts ----
        cv.rrect_stroke(
            px(lay.card2.x0),
            px(lay.card2.y0),
            px(lay.card2.x1),
            px(lay.card2.y1),
            px(CARD_R),
            stroke,
            p.card,
            p.card_border,
        );
        cv.hline(
            px(lay.card2.x0 + 1.0).round() as i32,
            px(lay.card2.x1 - 1.0).round() as i32,
            px(lay.card2_div_y).round() as i32,
            p.divider,
        );

        // Hotkey capture pills
        for (rect, clear_rect, val, hit_box, hit_clr, is_focused) in [
            (lay.hk_up, lay.hk_up_clear, self.hk_up, Hit::HotkeyUp, Hit::HotkeyUpClear, self.focus == Focus::HotkeyUp),
            (lay.hk_down, lay.hk_down_clear, self.hk_down, Hit::HotkeyDown, Hit::HotkeyDownClear, self.focus == Focus::HotkeyDown),
        ] {
            let fill = if is_focused {
                p.card
            } else if self.hover == hit_box || self.hover == hit_clr {
                p.ctrl_hover
            } else {
                p.ctrl_bg
            };
            let border = if is_focused { p.accent } else { p.ctrl_border };
            let sw = if is_focused { (1.8 * s).max(1.5) } else { stroke };
            cv.rrect_stroke(px(rect.x0), px(rect.y0), px(rect.x1), px(rect.y1), px(6.0), sw, fill, border);

            if val != 0 && !is_focused {
                let clr_hover = self.hover == hit_clr;
                if clr_hover {
                    cv.rrect(
                        px(clear_rect.x0),
                        px(clear_rect.y0),
                        px(clear_rect.x1),
                        px(clear_rect.y1),
                        px(4.0),
                        p.well,
                    );
                }
                let cx = px((clear_rect.x0 + clear_rect.x1) * 0.5);
                let cy = px(clear_rect.cy());
                let d = px(3.5);
                let lw = (0.8 * s).max(0.75);
                let col = if clr_hover { p.text } else { p.muted };
                cv.line(cx - d, cy - d, cx + d, cy + d, lw, col);
                cv.line(cx + d, cy - d, cx - d, cy + d, lw, col);
            }
        }

        // Segmented control: Step
        cv.rrect(
            px(lay.step_well.x0),
            px(lay.step_well.y0),
            px(lay.step_well.x1),
            px(lay.step_well.y1),
            px(6.0),
            p.well,
        );
        for (i, r) in lay.steps.iter().enumerate() {
            let selected = STEPS[i] == self.step;
            if selected {
                cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), stroke, p.seg_active, p.seg_active_border);
            } else if self.hover == Hit::Step(i) {
                cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), mix_rgb(p.well, p.seg_active, 0.5));
            }
        }

        // Segmented control: Popup mode
        cv.rrect(
            px(lay.popup_well.x0),
            px(lay.popup_well.y0),
            px(lay.popup_well.x1),
            px(lay.popup_well.y1),
            px(6.0),
            p.well,
        );
        for (i, r) in lay.popups.iter().enumerate() {
            let selected = i as u32 == self.popup;
            if selected {
                cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), stroke, p.seg_active, p.seg_active_border);
            } else if self.hover == Hit::Popup(i) {
                cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), mix_rgb(p.well, p.seg_active, 0.5));
            }
        }

        // Inline status / error banner
        if let (Some(eb), Some(b)) = (lay.error_box, &self.banner) {
            let (fill, border) = if b.is_error {
                (p.danger_bg, p.danger_border)
            } else {
                (mix_rgb(p.card, p.accent, 0.12), mix_rgb(p.card_border, p.accent, 0.35))
            };
            cv.rrect_stroke(
                px(eb.x0),
                px(eb.y0),
                px(eb.x1),
                px(eb.y1),
                px(6.0),
                stroke,
                fill,
                border,
            );
        }

        // Footer buttons
        let cancel_fill = if self.pressed == Hit::Cancel {
            p.ctrl_pressed
        } else if self.hover == Hit::Cancel {
            p.ctrl_hover
        } else {
            p.card
        };
        cv.rrect_stroke(
            px(lay.btn_cancel.x0),
            px(lay.btn_cancel.y0),
            px(lay.btn_cancel.x1),
            px(lay.btn_cancel.y1),
            px(6.0),
            stroke,
            cancel_fill,
            p.ctrl_border,
        );

        let save_fill = if self.pressed == Hit::Save {
            p.accent_pressed
        } else if self.hover == Hit::Save {
            p.accent_hover
        } else {
            p.accent
        };
        cv.rrect(
            px(lay.btn_save.x0),
            px(lay.btn_save.y0),
            px(lay.btn_save.x1),
            px(lay.btn_save.y1),
            px(6.0),
            save_fill,
        );
    }

    fn draw_texts(&self, dc: HDC, lay: &Layout) {
        let p = &self.pal;
        let s = self.scale();
        unsafe {
            SetBkMode(dc, TRANSPARENT);
            let draw_str = |text: &str, r: RectF, font: HFONT, rgb: u32, flags: DRAW_TEXT_FORMAT| {
                let mut wide: Vec<u16> = text.encode_utf16().collect();
                let mut rc = r.to_gdi(s);
                SelectObject(dc, HGDIOBJ(font.0));
                SetTextColor(dc, colorref(rgb));
                DrawTextW(dc, &mut wide, &mut rc, flags | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            };

            let inner_x0 = lay.card1.x0 + CARD_PAD;
            let inner_x1 = lay.card1.x1 - CARD_PAD;

            // ---- Card 1 header ----
            draw_str(
                tr("定时自动调节", "Scheduled brightness"),
                RectF::new(inner_x0, lay.card1.y0 + 10.0, lay.toggle_label.x0, lay.card1.y0 + 30.0),
                self.fonts.title,
                p.text,
                DT_LEFT,
            );
            draw_str(
                tr("按设定时间自动切换所有显示器亮度", "Automatically adjust all displays by time of day"),
                RectF::new(inner_x0, lay.card1.y0 + 30.0, lay.toggle_label.x0, lay.card1.y0 + 47.0),
                self.fonts.small,
                p.sub,
                DT_LEFT,
            );
            draw_str(
                if self.sched_enabled { tr("开", "On") } else { tr("关", "Off") },
                lay.toggle_label,
                self.fonts.body,
                if self.sched_enabled { p.text } else { p.sub },
                DT_RIGHT,
            );

            // ---- Schedule rules ----
            let dim_t = if self.sched_enabled { 0.0 } else { 0.45 };
            let row_text = mix_rgb(p.text, p.card, dim_t);
            let row_sub = mix_rgb(p.sub, p.card, dim_t);

            if let Some(er) = lay.empty_rules {
                draw_str(tr("暂无定时规则，点击下方添加", "No rules yet — add one below"), er, self.fonts.body, p.muted, DT_CENTER);
            } else {
                for (i, rg) in lay.rules.iter().enumerate() {
                    let rule = self.rules[i];
                    let h_str = match &self.focus {
                        Focus::RuleHour(idx, buf) if *idx == i => {
                            if buf.is_empty() {
                                format!("{:02}", rule.minutes / 60)
                            } else {
                                buf.clone()
                            }
                        }
                        _ => format!("{:02}", rule.minutes / 60),
                    };
                    let m_str = match &self.focus {
                        Focus::RuleMin(idx, buf) if *idx == i => {
                            if buf.is_empty() {
                                format!("{:02}", rule.minutes % 60)
                            } else {
                                buf.clone()
                            }
                        }
                        _ => format!("{:02}", rule.minutes % 60),
                    };
                    let h_col = if matches!(self.focus, Focus::RuleHour(idx, _) if idx == i) {
                        p.accent
                    } else {
                        row_text
                    };
                    let m_col = if matches!(self.focus, Focus::RuleMin(idx, _) if idx == i) {
                        p.accent
                    } else {
                        row_text
                    };
                    draw_str(&h_str, rg.hour, self.fonts.bold_sm, h_col, DT_CENTER);
                    draw_str(":", rg.colon, self.fonts.bold_sm, row_sub, DT_CENTER);
                    draw_str(&m_str, rg.min, self.fonts.bold_sm, m_col, DT_CENTER);

                    let pct = format!("{}%", rule.brightness);
                    draw_str(&pct, rg.val, self.fonts.body, row_text, DT_RIGHT);
                }
            }

            if let Some(ab) = lay.add_btn {
                draw_str(
                    tr("添加规则", "Add rule"),
                    RectF::new(ab.x0 + 25.0, ab.y0, ab.x1 - 6.0, ab.y1),
                    self.fonts.body,
                    p.text,
                    DT_LEFT,
                );
            }
            let sun_lbl = if self.sun_loading {
                tr("获取中…", "Detecting…")
            } else {
                tr("日出日落", "Sun times")
            };
            draw_str(
                sun_lbl,
                RectF::new(lay.sun_btn.x0 + 27.0, lay.sun_btn.y0, lay.sun_btn.x1 - 6.0, lay.sun_btn.y1),
                self.fonts.body,
                if self.sun_loading { p.sub } else { p.text },
                DT_LEFT,
            );
            draw_str(tr("滚轮或点击调时间", "Click or scroll time"), lay.add_hint, self.fonts.small, p.muted, DT_RIGHT);

            // Fade transition row
            let fade_lbl_r = RectF::new(inner_x0, lay.fade_well.y0, lay.fade_well.x0 - 12.0, lay.fade_well.y1);
            draw_str(tr("平滑过渡", "Transition"), fade_lbl_r, self.fonts.body, p.text, DT_LEFT);
            for (i, r) in lay.fades.iter().enumerate() {
                let selected = FADE_OPTIONS[i] == self.fade_secs;
                let lbl = fade_label(FADE_OPTIONS[i]);
                let font = if selected { self.fonts.bold_sm } else { self.fonts.small };
                let col = if selected { p.text } else { p.sub };
                draw_str(&lbl, *r, font, col, DT_CENTER);
            }

            // ---- Card 2 header ----
            draw_str(
                tr("全局快捷键", "Keyboard shortcuts"),
                RectF::new(inner_x0, lay.card2.y0 + 11.0, inner_x0 + 180.0, lay.card2.y0 + 33.0),
                self.fonts.title,
                p.text,
                DT_LEFT,
            );
            draw_str(
                tr("点击录入 · 退格清除", "Click to set · Backspace clears"),
                RectF::new(inner_x0 + 160.0, lay.card2.y0 + 11.0, inner_x1, lay.card2.y0 + 33.0),
                self.fonts.small,
                p.muted,
                DT_RIGHT,
            );

            // Row labels
            let label_r = |ctrl: RectF| RectF::new(inner_x0, ctrl.y0, ctrl.x0 - 12.0, ctrl.y1);
            draw_str(tr("增加亮度", "Brighter"), label_r(lay.hk_up), self.fonts.body, p.text, DT_LEFT);
            draw_str(tr("降低亮度", "Dimmer"), label_r(lay.hk_down), self.fonts.body, p.text, DT_LEFT);
            draw_str(tr("每次调节幅度", "Step size"), label_r(lay.step_well), self.fonts.body, p.text, DT_LEFT);
            draw_str(tr("快捷键弹窗提示", "Show popup"), label_r(lay.popup_well), self.fonts.body, p.text, DT_LEFT);

            // Hotkey box texts
            for (rect, val, is_focused) in [
                (lay.hk_up, self.hk_up, self.focus == Focus::HotkeyUp),
                (lay.hk_down, self.hk_down, self.focus == Focus::HotkeyDown),
            ] {
                let text_r = RectF::new(rect.x0 + 10.0, rect.y0, rect.x1 - 28.0, rect.y1);
                if is_focused {
                    draw_str(tr("请按下组合键…", "Press shortcut…"), text_r, self.fonts.body, p.accent, DT_LEFT);
                } else if val == 0 {
                    draw_str(tr("未设置", "None"), text_r, self.fonts.body, p.muted, DT_LEFT);
                } else {
                    let s_hk = describe(val);
                    draw_str(&s_hk, text_r, self.fonts.bold_sm, p.text, DT_LEFT | DT_END_ELLIPSIS);
                }
            }

            // Step segments
            for (i, r) in lay.steps.iter().enumerate() {
                let selected = STEPS[i] == self.step;
                let lbl = format!("{}%", STEPS[i]);
                let font = if selected { self.fonts.bold_sm } else { self.fonts.small };
                let col = if selected { p.text } else { p.sub };
                draw_str(&lbl, *r, font, col, DT_CENTER);
            }

            // Popup segments
            for (i, r) in lay.popups.iter().enumerate() {
                let selected = i as u32 == self.popup;
                let font = if selected { self.fonts.bold_sm } else { self.fonts.small };
                let col = if selected { p.text } else { p.sub };
                draw_str(popup_short_label(i), *r, font, col, DT_CENTER);
            }

            // Inline status / error banner
            if let (Some(eb), Some(b)) = (lay.error_box, &self.banner) {
                let tr_rect = RectF::new(eb.x0 + 12.0, eb.y0, eb.x1 - 12.0, eb.y1);
                let col = if b.is_error { p.danger } else { p.text };
                draw_str(&b.text, tr_rect, self.fonts.small, col, DT_LEFT | DT_END_ELLIPSIS);
            }

            // Footer buttons
            draw_str(tr("取消", "Cancel"), lay.btn_cancel, self.fonts.body, p.text, DT_CENTER);
            draw_str(tr("保存", "Save"), lay.btn_save, self.fonts.bold_sm, p.accent_text, DT_CENTER);
        }
    }
}

pub struct SettingsWindow {
    pub hwnd: HWND,
    icon: HICON,
}

impl SettingsWindow {
    pub fn open(owner: HWND, hk: Hotkeys, sched: &Schedule, font_face: PCWSTR, icon: HICON) -> Option<Self> {
        unsafe {
            let hinst = HINSTANCE::from(GetModuleHandleW(None).ok()?);
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            RegisterClassExW(&wc);

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let hm = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(hm, &mut mi);
            let (mut dpi, mut _dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(hm, MDT_EFFECTIVE_DPI, &mut dpi, &mut _dy);
            let s = dpi as f32 / 96.0;

            let rules = if sched.rules.is_empty() {
                vec![
                    Rule { minutes: 8 * 60, brightness: 80 },
                    Rule { minutes: 22 * 60, brightness: 30 },
                ]
            } else {
                sched.rules.iter().take(MAX_RULES).copied().collect()
            };
            let lay = Layout::compute(rules.len(), false);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: (WIN_W * s).round() as i32,
                bottom: (lay.total_h * s).round() as i32,
            };
            let _ = AdjustWindowRectExForDpi(&mut rc, style, false, WINDOW_EX_STYLE(0), dpi);
            let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
            let wa = mi.rcWork;
            let (x, y) = (
                wa.left + (wa.right - wa.left - w) / 2,
                wa.top + (wa.bottom - wa.top - h) / 2,
            );

            let title = HSTRING::from(tr("AutoLumi – 设置", "AutoLumi – Settings"));
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                &title,
                style,
                x,
                y,
                w,
                h,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let theme = Theme::load();
            let pal = Palette::from_theme(&theme);
            let fonts = Fonts::new(dpi, font_face);

            let state = Box::into_raw(Box::new(WinState {
                owner,
                hwnd,
                dpi,
                face: font_face,
                theme,
                pal,
                fonts,
                sched_enabled: sched.enabled,
                rules,
                fade_secs: sched.fade_secs,
                hk_up: hk.up,
                hk_down: hk.down,
                step: hk.step,
                popup: hk.popup.min(POPUP_NEVER),
                hover: Hit::None,
                pressed: Hit::None,
                drag_rule: None,
                focus: Focus::None,
                banner: None,
                sun_loading: false,
                tracking: false,
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);

            // Match Windows 11 theme: dark title bar, rounded corners, seamless caption color.
            let dark = BOOL::from((*state).theme.dark);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const c_void, 4);
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const _ as *const c_void, 4);
            let cap_col = colorref((*state).pal.bg);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &cap_col as *const _ as *const c_void, 4);

            if !icon.is_invalid() {
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
            }
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
            let _ = SetFocus(hwnd);

            Some(Self { hwnd, icon })
        }
    }

    pub fn read(&self) -> std::result::Result<(Hotkeys, Schedule), String> {
        unsafe {
            let ptr = GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut WinState;
            if ptr.is_null() {
                return Err(tr("设置窗口状态异常。", "Settings window state error.").into());
            }
            (*ptr).build_result()
        }
    }

    pub fn error(&self, text: &str) {
        unsafe {
            let ptr = GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut WinState;
            if !ptr.is_null() {
                (*ptr).set_banner(true, text.to_string());
            }
        }
    }
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        unsafe {
            let ptr = SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) as *mut WinState;
            let _ = DestroyWindow(self.hwnd);
            if !ptr.is_null() {
                let st = Box::from_raw(ptr);
                st.fonts.destroy();
            }
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

fn mouse_logical(l: LPARAM, dpi: u32) -> (f32, f32) {
    let x = (l.0 as i16) as f32;
    let y = ((l.0 >> 16) as i16) as f32;
    let inv = 96.0 / dpi as f32;
    (x * inv, y * inv)
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

fn capture_hotkey(vk: u32, lparam: LPARAM) -> Option<u32> {
    if is_modifier_vk(vk) {
        return None;
    }
    let mut flags = 0u32;
    unsafe {
        if GetKeyState(VK_SHIFT.0 as i32) < 0 {
            flags |= HOTKEYF_SHIFT;
        }
        if GetKeyState(VK_CONTROL.0 as i32) < 0 {
            flags |= HOTKEYF_CONTROL;
        }
        if GetKeyState(VK_MENU.0 as i32) < 0 {
            flags |= HOTKEYF_ALT;
        }
    }
    if ((lparam.0 as u32) >> 24) & 1 != 0 {
        flags |= HOTKEYF_EXT;
    }
    Some(((flags & 0xFF) << 8) | (vk & 0xFF))
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WinState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let st = &mut *ptr;

    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            st.paint();
            return LRESULT(0);
        }
        WM_SUN_RESULT => {
            let sun = Box::from_raw(l.0 as *mut SunTimes);
            st.apply_sun_times(*sun);
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            let new_dpi = (w.0 & 0xFFFF) as u32;
            if new_dpi > 0 && new_dpi != st.dpi {
                st.dpi = new_dpi;
                st.fonts.destroy();
                st.fonts = Fonts::new(new_dpi, st.face);
                let suggested = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                st.resize_to_fit();
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_SETTINGCHANGE => {
            let new_theme = Theme::load();
            if new_theme.dark != st.theme.dark || new_theme.accent != st.theme.accent {
                st.theme = new_theme;
                st.pal = Palette::from_theme(&st.theme);
                let dark = BOOL::from(st.theme.dark);
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const c_void, 4);
                let cap_col = colorref(st.pal.bg);
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &cap_col as *const _ as *const c_void, 4);
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            if (l.0 & 0xFFFF) as u32 == HTCLIENT {
                let cursor = if st.hover != Hit::None || st.drag_rule.is_some() {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                if let Ok(hcur) = LoadCursorW(None, cursor) {
                    SetCursor(hcur);
                    return LRESULT(1);
                }
            }
        }
        WM_MOUSEMOVE => {
            if !st.tracking {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                st.tracking = true;
            }
            let (lx, ly) = mouse_logical(l, st.dpi);
            if let Some(i) = st.drag_rule {
                st.set_rule_brightness_from_x(i, lx);
                return LRESULT(0);
            }
            let h = st.hit_test(lx, ly);
            if h != st.hover {
                st.hover = h;
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            st.tracking = false;
            if st.hover != Hit::None {
                st.hover = Hit::None;
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            let _ = SetFocus(hwnd);
            let (lx, ly) = mouse_logical(l, st.dpi);
            let h = st.hit_test(lx, ly);
            st.clear_banner();

            match h {
                Hit::RuleSlider(i) => {
                    st.commit_time_focus();
                    st.drag_rule = Some(i);
                    let _ = SetCapture(hwnd);
                    st.set_rule_brightness_from_x(i, lx);
                }
                Hit::RuleHour(i) => {
                    st.commit_time_focus();
                    st.focus = Focus::RuleHour(i, String::new());
                    st.invalidate();
                }
                Hit::RuleMin(i) => {
                    st.commit_time_focus();
                    st.focus = Focus::RuleMin(i, String::new());
                    st.invalidate();
                }
                Hit::HotkeyUp => {
                    st.commit_time_focus();
                    st.focus = Focus::HotkeyUp;
                    st.invalidate();
                }
                Hit::HotkeyDown => {
                    st.commit_time_focus();
                    st.focus = Focus::HotkeyDown;
                    st.invalidate();
                }
                Hit::None => {
                    if st.focus != Focus::None {
                        st.commit_time_focus();
                        st.invalidate();
                    }
                }
                _ => {
                    st.commit_time_focus();
                    st.pressed = h;
                    let _ = SetCapture(hwnd);
                    st.invalidate();
                }
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            let (lx, ly) = mouse_logical(l, st.dpi);
            if st.drag_rule.take().is_some() {
                let _ = ReleaseCapture();
                st.hover = st.hit_test(lx, ly);
                st.invalidate();
                return LRESULT(0);
            }
            let pressed = std::mem::replace(&mut st.pressed, Hit::None);
            if pressed != Hit::None {
                let _ = ReleaseCapture();
                let cur = st.hit_test(lx, ly);
                if cur == pressed {
                    match pressed {
                        Hit::SchedToggle => st.sched_enabled = !st.sched_enabled,
                        Hit::RuleDelete(i) => st.delete_rule(i),
                        Hit::AddRule => st.add_rule(),
                        Hit::SunTimes => st.start_sun_detect(),
                        Hit::Fade(i) => st.fade_secs = FADE_OPTIONS[i],
                        Hit::HotkeyUpClear => st.hk_up = 0,
                        Hit::HotkeyDownClear => st.hk_down = 0,
                        Hit::Step(i) => st.step = STEPS[i],
                        Hit::Popup(i) => st.popup = i as u32,
                        Hit::Save => {
                            st.post_done(true);
                            return LRESULT(0);
                        }
                        Hit::Cancel => {
                            st.post_done(false);
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
                st.hover = st.hit_test(lx, ly);
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_CAPTURECHANGED => {
            if st.drag_rule.take().is_some() || st.pressed != Hit::None {
                st.pressed = Hit::None;
                st.invalidate();
            }
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            let delta = ((w.0 >> 16) as i16) as i32;
            let step_dir = if delta > 0 { 1 } else { -1 };
            let mut pt = POINT {
                x: (l.0 & 0xFFFF) as i16 as i32,
                y: ((l.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut pt);
            let inv = 96.0 / st.dpi as f32;
            let h = st.hit_test(pt.x as f32 * inv, pt.y as f32 * inv);
            match h {
                Hit::RuleHour(i) => {
                    if let Some(r) = st.rules.get_mut(i) {
                        let hh = ((r.minutes / 60) as i32 + step_dir).rem_euclid(24) as u16;
                        r.minutes = hh * 60 + (r.minutes % 60);
                        st.invalidate();
                    }
                }
                Hit::RuleMin(i) => {
                    if let Some(r) = st.rules.get_mut(i) {
                        let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
                        let inc = if shift { 1 } else { 5 };
                        let mm = ((r.minutes % 60) as i32 + step_dir * inc).rem_euclid(60) as u16;
                        r.minutes = (r.minutes / 60) * 60 + mm;
                        st.invalidate();
                    }
                }
                Hit::RuleSlider(i) => {
                    if let Some(r) = st.rules.get_mut(i) {
                        r.brightness = (r.brightness as i32 + step_dir * 5).clamp(0, 100) as u32;
                        st.invalidate();
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = (w.0 & 0xFFFF) as u32;
            st.clear_banner();

            // Hotkey capture mode
            if st.focus == Focus::HotkeyUp || st.focus == Focus::HotkeyDown {
                if vk == VK_ESCAPE.0 as u32 {
                    st.focus = Focus::None;
                    st.invalidate();
                    return LRESULT(0);
                }
                let no_mod = GetKeyState(VK_CONTROL.0 as i32) >= 0
                    && GetKeyState(VK_MENU.0 as i32) >= 0
                    && GetKeyState(VK_SHIFT.0 as i32) >= 0;
                if (vk == VK_BACK.0 as u32 || vk == VK_DELETE.0 as u32) && no_mod {
                    if st.focus == Focus::HotkeyUp {
                        st.hk_up = 0;
                    } else {
                        st.hk_down = 0;
                    }
                    st.focus = Focus::None;
                    st.invalidate();
                    return LRESULT(0);
                }
                if let Some(encoded) = capture_hotkey(vk, l) {
                    if st.focus == Focus::HotkeyUp {
                        st.hk_up = encoded;
                    } else {
                        st.hk_down = encoded;
                    }
                    st.focus = Focus::None;
                    st.invalidate();
                }
                return LRESULT(0);
            }

            // Time pill keyboard navigation (Up/Down/Left/Right/Backspace/Enter/Esc)
            match st.focus.clone() {
                Focus::RuleHour(i, mut buf) => match vk {
                    0x26 /* VK_UP */ | 0x28 /* VK_DOWN */ => {
                        let d = if vk == 0x26 { 1 } else { -1 };
                        if let Some(r) = st.rules.get_mut(i) {
                            let hh = ((r.minutes / 60) as i32 + d).rem_euclid(24) as u16;
                            r.minutes = hh * 60 + (r.minutes % 60);
                        }
                        st.focus = Focus::RuleHour(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x08 /* VK_BACK */ => {
                        buf.pop();
                        st.focus = Focus::RuleHour(i, buf);
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x09 /* VK_TAB */ | 0x27 /* VK_RIGHT */ => {
                        st.commit_time_focus();
                        st.focus = Focus::RuleMin(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x0D /* VK_RETURN */ | 0x1B /* VK_ESCAPE */ => {
                        st.commit_time_focus();
                        st.invalidate();
                        return LRESULT(0);
                    }
                    _ => {}
                },
                Focus::RuleMin(i, mut buf) => match vk {
                    0x26 /* VK_UP */ | 0x28 /* VK_DOWN */ => {
                        let d = if vk == 0x26 { 1 } else { -1 };
                        if let Some(r) = st.rules.get_mut(i) {
                            let mm = ((r.minutes % 60) as i32 + d).rem_euclid(60) as u16;
                            r.minutes = (r.minutes / 60) * 60 + mm;
                        }
                        st.focus = Focus::RuleMin(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x08 /* VK_BACK */ => {
                        buf.pop();
                        st.focus = Focus::RuleMin(i, buf);
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x25 /* VK_LEFT */ => {
                        st.commit_time_focus();
                        st.focus = Focus::RuleHour(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x0D /* VK_RETURN */ | 0x1B /* VK_ESCAPE */ => {
                        st.commit_time_focus();
                        st.invalidate();
                        return LRESULT(0);
                    }
                    _ => {}
                },
                Focus::None => {
                    if vk == VK_ESCAPE.0 as u32 {
                        st.post_done(false);
                        return LRESULT(0);
                    }
                    if vk == VK_RETURN.0 as u32 {
                        st.post_done(true);
                        return LRESULT(0);
                    }
                }
                _ => {}
            }
        }
        WM_CHAR => {
            let ch = (w.0 & 0xFFFF) as u32;
            if let Some(c) = char::from_u32(ch) {
                if c.is_ascii_digit() {
                    match st.focus.clone() {
                        Focus::RuleHour(i, mut buf) => {
                            if buf.len() >= 2 {
                                buf.clear();
                            }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let (Some(r), Ok(h)) = (st.rules.get_mut(i), buf.parse::<u16>()) {
                                    r.minutes = h.min(23) * 60 + (r.minutes % 60);
                                }
                                st.focus = Focus::RuleMin(i, String::new());
                            } else {
                                st.focus = Focus::RuleHour(i, buf);
                            }
                            st.invalidate();
                            return LRESULT(0);
                        }
                        Focus::RuleMin(i, mut buf) => {
                            if buf.len() >= 2 {
                                buf.clear();
                            }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let (Some(r), Ok(m)) = (st.rules.get_mut(i), buf.parse::<u16>()) {
                                    r.minutes = (r.minutes / 60) * 60 + m.min(59);
                                }
                                st.focus = Focus::None;
                            } else {
                                st.focus = Focus::RuleMin(i, buf);
                            }
                            st.invalidate();
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
            }
        }
        WM_CLOSE => {
            st.post_done(false);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
