//! Reusable self-drawn Windows 11 Fluent Design primitives for Settings.

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use crate::gfx::Canvas;
use crate::{colorref, Theme};

pub const WIN_W: f32 = 468.0;
pub const PAD: f32 = 16.0;
pub const CARD_W: f32 = WIN_W - PAD * 2.0;
pub const CARD_R: f32 = 8.0;
pub const CARD_PAD: f32 = 16.0;

#[derive(Clone, Copy)]
pub struct RectF {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl RectF {
    pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn cx(&self) -> f32 {
        (self.x0 + self.x1) * 0.5
    }

    pub fn cy(&self) -> f32 {
        (self.y0 + self.y1) * 0.5
    }

    pub fn to_gdi(&self, s: f32) -> RECT {
        RECT {
            left: (self.x0 * s).round() as i32,
            top: (self.y0 * s).round() as i32,
            right: (self.x1 * s).round() as i32,
            bottom: (self.y1 * s).round() as i32,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub card: u32,
    pub card_border: u32,
    pub divider: u32,
    pub ctrl_bg: u32,
    pub ctrl_hover: u32,
    pub ctrl_pressed: u32,
    pub ctrl_border: u32,
    pub well: u32,
    pub seg_active: u32,
    pub seg_active_border: u32,
    pub text: u32,
    pub sub: u32,
    pub muted: u32,
    pub track: u32,
    pub thumb: u32,
    pub thumb_edge: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_pressed: u32,
    pub accent_text: u32,
    pub danger: u32,
    pub danger_bg: u32,
    pub danger_border: u32,
    pub toggle_off_border: u32,
    pub toggle_off_knob: u32,
}

impl Palette {
    pub fn from_theme(t: &Theme) -> Self {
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

pub fn luma(rgb: u32) -> f32 {
    let r = ((rgb >> 16) & 0xFF) as f32;
    let g = ((rgb >> 8) & 0xFF) as f32;
    let b = (rgb & 0xFF) as f32;
    0.299 * r + 0.587 * g + 0.114 * b
}

pub fn shade_rgb(rgb: u32, delta: f32) -> u32 {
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

pub fn mix_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        ((ca + (cb - ca) * t).clamp(0.0, 255.0).round() as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

pub struct Fonts {
    pub title: HFONT,
    pub body: HFONT,
    pub bold_sm: HFONT,
    pub small: HFONT,
}

impl Fonts {
    pub fn new(dpi: u32, face: PCWSTR) -> Self {
        let s = dpi as f32 / 96.0;
        let px = |pt: f32| (pt * s).round() as i32;
        Self {
            title: make_font(px(14.5), FW_SEMIBOLD.0 as i32, face),
            body: make_font(px(13.0), FW_NORMAL.0 as i32, face),
            bold_sm: make_font(px(12.5), FW_SEMIBOLD.0 as i32, face),
            small: make_font(px(11.5), FW_NORMAL.0 as i32, face),
        }
    }

    pub fn destroy(self) {
        unsafe {
            for f in [self.title, self.body, self.bold_sm, self.small] {
                if !f.is_invalid() {
                    let _ = DeleteObject(HGDIOBJ(f.0));
                }
            }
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

pub unsafe fn draw_str(dc: HDC, text: &str, r: RectF, font: HFONT, rgb: u32, flags: DRAW_TEXT_FORMAT, s: f32) {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let mut rc = r.to_gdi(s);
    SelectObject(dc, HGDIOBJ(font.0));
    SetTextColor(dc, colorref(rgb));
    DrawTextW(dc, &mut wide, &mut rc, flags | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
}

pub fn draw_card(cv: &mut Canvas, r: RectF, div_y: Option<f32>, p: &Palette, s: f32) {
    let px = |v: f32| v * s;
    let stroke = (1.0 * s).max(1.0);
    cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(CARD_R), stroke, p.card, p.card_border);
    if let Some(dy) = div_y {
        cv.hline(px(r.x0 + 1.0).round() as i32, px(r.x1 - 1.0).round() as i32, px(dy).round() as i32, p.divider);
    }
}

pub fn draw_toggle(cv: &mut Canvas, r: RectF, on: bool, hovered: bool, pressed: bool, p: &Palette, s: f32) {
    let px = |v: f32| v * s;
    let tog_r = px(10.0);
    if on {
        let fill = if pressed {
            p.accent_pressed
        } else if hovered {
            p.accent_hover
        } else {
            p.accent
        };
        cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), tog_r, fill);
        let knob_r = if hovered { 6.5 } else { 6.0 };
        cv.circle(px(r.x1 - 10.0), px(r.cy()), px(knob_r), p.accent_text);
    } else {
        let fill = if hovered { p.ctrl_hover } else { p.card };
        cv.rrect_stroke(
            px(r.x0),
            px(r.y0),
            px(r.x1),
            px(r.y1),
            tog_r,
            (1.25 * s).max(1.0),
            fill,
            p.toggle_off_border,
        );
        let knob_r = if hovered { 6.5 } else { 5.5 };
        cv.circle(px(r.x0 + 10.0), px(r.cy()), px(knob_r), p.toggle_off_knob);
    }
}

pub fn draw_segment_group(
    cv: &mut Canvas,
    well: RectF,
    items: &[RectF],
    selected_idx: Option<usize>,
    hover_idx: Option<usize>,
    p: &Palette,
    s: f32,
) {
    let px = |v: f32| v * s;
    let stroke = (1.0 * s).max(1.0);
    cv.rrect(px(well.x0), px(well.y0), px(well.x1), px(well.y1), px(6.0), p.well);
    for (i, r) in items.iter().enumerate() {
        if selected_idx == Some(i) {
            cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), stroke, p.seg_active, p.seg_active_border);
        } else if hover_idx == Some(i) {
            cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.5), mix_rgb(p.well, p.seg_active, 0.5));
        }
    }
}

pub fn draw_button(cv: &mut Canvas, r: RectF, hovered: bool, pressed: bool, primary: bool, p: &Palette, s: f32) {
    let px = |v: f32| v * s;
    let stroke = (1.0 * s).max(1.0);
    if primary {
        let fill = if pressed {
            p.accent_pressed
        } else if hovered {
            p.accent_hover
        } else {
            p.accent
        };
        cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(6.0), fill);
    } else {
        let fill = if pressed {
            p.ctrl_pressed
        } else if hovered {
            p.ctrl_hover
        } else {
            p.ctrl_bg
        };
        cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(6.0), stroke, fill, p.ctrl_border);
    }
}

pub fn draw_pill(cv: &mut Canvas, r: RectF, radius: f32, hovered: bool, focused: bool, p: &Palette, s: f32) {
    let px = |v: f32| v * s;
    let stroke = (1.0 * s).max(1.0);
    let fill = if focused {
        p.card
    } else if hovered {
        p.ctrl_hover
    } else {
        p.ctrl_bg
    };
    let border = if focused { p.accent } else { p.ctrl_border };
    let sw = if focused { (1.8 * s).max(1.5) } else { stroke };
    cv.rrect_stroke(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(radius), sw, fill, border);
}

pub fn draw_slider(
    cv: &mut Canvas,
    r: RectF,
    cy: f32,
    val_0_to_1: f32,
    dim_t: f32,
    active: bool,
    hovered: bool,
    p: &Palette,
    s: f32,
) {
    let px = |v: f32| v * s;
    let sx0 = px(r.x0);
    let sx1 = px(r.x1);
    let scy = px(cy);
    let tx = sx0 + (sx1 - sx0) * val_0_to_1.clamp(0.0, 1.0);
    let (ty0, ty1) = (scy - px(2.0), scy + px(2.0));
    let track_col = mix_rgb(p.track, p.card, dim_t);
    let fill_col = mix_rgb(p.accent, p.track, dim_t);
    cv.rrect(sx0, ty0, sx1, ty1, px(2.0), track_col);
    cv.rrect(sx0, ty0, tx, ty1, px(2.0), fill_col);

    cv.circle(tx, scy, px(8.0), p.thumb_edge);
    cv.circle(tx, scy, px(7.0), p.thumb);
    let inner = if active { 3.8 } else if hovered { 5.2 } else { 4.5 };
    cv.circle(tx, scy, px(inner), fill_col);
}

pub fn draw_clear_x(cv: &mut Canvas, r: RectF, hovered: bool, p: &Palette, s: f32) {
    let px = |v: f32| v * s;
    if hovered {
        cv.rrect(px(r.x0), px(r.y0), px(r.x1), px(r.y1), px(4.0), p.well);
    }
    let cx = px(r.cx());
    let cy = px(r.cy());
    let d = px(3.5);
    let lw = (0.8 * s).max(0.75);
    let col = if hovered { p.text } else { p.muted };
    cv.line(cx - d, cy - d, cx + d, cy + d, lw, col);
    cv.line(cx + d, cy - d, cx - d, cy + d, lw, col);
}
