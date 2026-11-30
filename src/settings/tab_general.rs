//! Tab 3: Global keyboard shortcuts, startup, and shared sunrise/sunset location status.

use windows::Win32::Graphics::Gdi::*;

use super::widgets::*;
use super::{Focus, Hit, WinState};
use crate::gfx::Canvas;
use crate::i18n::tr;
use crate::shortcuts::{describe, STEPS};

const HK_ROW_H: f32 = 40.0;

pub struct GeneralLayout {
    pub card_hk: RectF,
    pub card_hk_div_y: f32,
    pub hk_up: RectF,
    pub hk_up_clear: RectF,
    pub hk_down: RectF,
    pub hk_down_clear: RectF,
    pub step_well: RectF,
    pub steps: [RectF; 5],
    pub popup_well: RectF,
    pub popups: [RectF; 3],
    pub card_sys: RectF,
    pub card_sys_div_y: f32,
    pub autostart_toggle: RectF,
    pub autostart_label: RectF,
    pub sun_refresh_btn: RectF,
    pub sun_status: RectF,
    pub bottom_y: f32,
}

impl GeneralLayout {
    pub fn compute(y0: f32) -> Self {
        let cx0 = PAD;
        let cx1 = WIN_W - PAD;
        let inner_x0 = cx0 + CARD_PAD;
        let inner_x1 = cx1 - CARD_PAD;

        let card_hk_div_y = y0 + 42.0;
        let mut y = card_hk_div_y + 10.0;

        let pill_x0 = inner_x0 + 132.0;
        let hk_up = RectF::new(pill_x0, y + 4.0, inner_x1, y + 34.0);
        let hk_up_clear = RectF::new(hk_up.x1 - 24.0, hk_up.y0 + 4.0, hk_up.x1 - 4.0, hk_up.y1 - 4.0);
        y += HK_ROW_H;

        let hk_down = RectF::new(pill_x0, y + 4.0, inner_x1, y + 34.0);
        let hk_down_clear = RectF::new(hk_down.x1 - 24.0, hk_down.y0 + 4.0, hk_down.x1 - 4.0, hk_down.y1 - 4.0);
        y += HK_ROW_H;

        let step_well = RectF::new(pill_x0, y + 5.0, inner_x1, y + 33.0);
        let sw = (step_well.w() - 6.0) / 5.0;
        let steps = std::array::from_fn(|i| {
            let x0 = step_well.x0 + 3.0 + i as f32 * sw;
            RectF::new(x0, step_well.y0 + 3.0, x0 + sw, step_well.y1 - 3.0)
        });
        y += HK_ROW_H;

        let popup_well = RectF::new(pill_x0, y + 5.0, inner_x1, y + 33.0);
        let pw = (popup_well.w() - 6.0) / 3.0;
        let popups = std::array::from_fn(|i| {
            let x0 = popup_well.x0 + 3.0 + i as f32 * pw;
            RectF::new(x0, popup_well.y0 + 3.0, x0 + pw, popup_well.y1 - 3.0)
        });
        y += HK_ROW_H + 10.0;
        let card_hk = RectF::new(cx0, y0, cx1, y);

        // Card 2: General & Location
        y += 12.0;
        let c2_y0 = y;
        let card_sys_div_y = c2_y0 + 42.0;
        y = card_sys_div_y + 10.0;
        let autostart_toggle = RectF::new(inner_x1 - 40.0, y + 6.0, inner_x1, y + 26.0);
        let autostart_label = RectF::new(autostart_toggle.x0 - 34.0, y + 6.0, autostart_toggle.x0 - 8.0, y + 26.0);
        y += 34.0;

        let sun_refresh_btn = RectF::new(inner_x1 - 92.0, y + 4.0, inner_x1, y + 32.0);
        let sun_status = RectF::new(inner_x0, y + 4.0, sun_refresh_btn.x0 - 10.0, y + 32.0);
        y += 38.0 + 10.0;
        let card_sys = RectF::new(cx0, c2_y0, cx1, y);

        Self {
            card_hk,
            card_hk_div_y,
            hk_up,
            hk_up_clear,
            hk_down,
            hk_down_clear,
            step_well,
            steps,
            popup_well,
            popups,
            card_sys,
            card_sys_div_y,
            autostart_toggle,
            autostart_label,
            sun_refresh_btn,
            sun_status,
            bottom_y: y,
        }
    }

    pub fn hit_test(&self, lx: f32, ly: f32, hk_up_val: u32, hk_down_val: u32) -> Hit {
        if hk_up_val != 0 && self.hk_up_clear.contains(lx, ly) {
            return Hit::HotkeyUpClear;
        }
        if self.hk_up.contains(lx, ly) {
            return Hit::HotkeyUp;
        }
        if hk_down_val != 0 && self.hk_down_clear.contains(lx, ly) {
            return Hit::HotkeyDownClear;
        }
        if self.hk_down.contains(lx, ly) {
            return Hit::HotkeyDown;
        }
        for (i, r) in self.steps.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Step(i);
            }
        }
        for (i, r) in self.popups.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Popup(i);
            }
        }
        if self.autostart_toggle.contains(lx, ly) || self.autostart_label.contains(lx, ly) {
            return Hit::AutostartToggle;
        }
        if self.sun_refresh_btn.contains(lx, ly) {
            return Hit::SunRefresh;
        }
        Hit::None
    }
}

fn popup_short_label(i: usize) -> &'static str {
    match i {
        0 => tr("始终", "Always"),
        1 => tr("游戏时隐藏", "Not in games"),
        _ => tr("从不", "Never"),
    }
}

pub fn draw_shapes(st: &WinState, cv: &mut Canvas, lay: &GeneralLayout) {
    let p = &st.pal;
    let s = st.scale();

    draw_card(cv, lay.card_hk, Some(lay.card_hk_div_y), p, s);

    for (rect, clear_rect, val, hit_box, hit_clr, is_focused) in [
        (lay.hk_up, lay.hk_up_clear, st.hk_up, Hit::HotkeyUp, Hit::HotkeyUpClear, st.focus == Focus::HotkeyUp),
        (lay.hk_down, lay.hk_down_clear, st.hk_down, Hit::HotkeyDown, Hit::HotkeyDownClear, st.focus == Focus::HotkeyDown),
    ] {
        let hovered = st.hover == hit_box || st.hover == hit_clr;
        draw_pill(cv, rect, 6.0, hovered, is_focused, p, s);
        if val != 0 && !is_focused {
            draw_clear_x(cv, clear_rect, st.hover == hit_clr, p, s);
        }
    }

    let sel_step = STEPS.iter().position(|&v| v == st.step);
    let hover_step = match st.hover {
        Hit::Step(i) => Some(i),
        _ => None,
    };
    draw_segment_group(cv, lay.step_well, &lay.steps, sel_step, hover_step, p, s);

    let sel_popup = Some(st.popup as usize);
    let hover_popup = match st.hover {
        Hit::Popup(i) => Some(i),
        _ => None,
    };
    draw_segment_group(cv, lay.popup_well, &lay.popups, sel_popup, hover_popup, p, s);

    draw_card(cv, lay.card_sys, Some(lay.card_sys_div_y), p, s);
    draw_toggle(
        cv,
        lay.autostart_toggle,
        st.autostart,
        st.hover == Hit::AutostartToggle,
        st.pressed == Hit::AutostartToggle,
        p,
        s,
    );
    draw_button(
        cv,
        lay.sun_refresh_btn,
        !st.sun_loading && st.hover == Hit::SunRefresh,
        st.sun_loading || st.pressed == Hit::SunRefresh,
        false,
        p,
        s,
    );
}

pub unsafe fn draw_texts(st: &WinState, dc: HDC, lay: &GeneralLayout) {
    let p = &st.pal;
    let s = st.scale();
    let inner_x0 = lay.card_hk.x0 + CARD_PAD;
    let inner_x1 = lay.card_hk.x1 - CARD_PAD;

    draw_str(
        dc,
        tr("全局快捷键", "Keyboard shortcuts"),
        RectF::new(inner_x0, lay.card_hk.y0 + 11.0, inner_x0 + 180.0, lay.card_hk.y0 + 33.0),
        st.fonts.title,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        tr("点击录入 · 退格清除", "Click to set · Backspace clears"),
        RectF::new(inner_x0 + 160.0, lay.card_hk.y0 + 11.0, inner_x1, lay.card_hk.y0 + 33.0),
        st.fonts.small,
        p.muted,
        DT_RIGHT,
        s,
    );

    let label_r = |ctrl: RectF| RectF::new(inner_x0, ctrl.y0, ctrl.x0 - 12.0, ctrl.y1);
    draw_str(dc, tr("增加亮度", "Brighter"), label_r(lay.hk_up), st.fonts.body, p.text, DT_LEFT, s);
    draw_str(dc, tr("降低亮度", "Dimmer"), label_r(lay.hk_down), st.fonts.body, p.text, DT_LEFT, s);
    draw_str(dc, tr("每次调节幅度", "Step size"), label_r(lay.step_well), st.fonts.body, p.text, DT_LEFT, s);
    draw_str(dc, tr("快捷键弹窗提示", "Show popup"), label_r(lay.popup_well), st.fonts.body, p.text, DT_LEFT, s);

    for (rect, val, is_focused) in [
        (lay.hk_up, st.hk_up, st.focus == Focus::HotkeyUp),
        (lay.hk_down, st.hk_down, st.focus == Focus::HotkeyDown),
    ] {
        let text_r = RectF::new(rect.x0 + 10.0, rect.y0, rect.x1 - 28.0, rect.y1);
        if is_focused {
            draw_str(dc, tr("请按下组合键…", "Press shortcut…"), text_r, st.fonts.body, p.accent, DT_LEFT, s);
        } else if val == 0 {
            draw_str(dc, tr("未设置", "None"), text_r, st.fonts.body, p.muted, DT_LEFT, s);
        } else {
            let s_hk = describe(val);
            draw_str(dc, &s_hk, text_r, st.fonts.bold_sm, p.text, DT_LEFT | DT_END_ELLIPSIS, s);
        }
    }

    for (i, r) in lay.steps.iter().enumerate() {
        let selected = STEPS[i] == st.step;
        let lbl = format!("{}%", STEPS[i]);
        let font = if selected { st.fonts.bold_sm } else { st.fonts.small };
        let col = if selected { p.text } else { p.sub };
        draw_str(dc, &lbl, *r, font, col, DT_CENTER, s);
    }

    for (i, r) in lay.popups.iter().enumerate() {
        let selected = i as u32 == st.popup;
        let font = if selected { st.fonts.bold_sm } else { st.fonts.small };
        let col = if selected { p.text } else { p.sub };
        draw_str(dc, popup_short_label(i), *r, font, col, DT_CENTER, s);
    }

    // Card 2: System & Location
    draw_str(
        dc,
        tr("系统与定位", "System & location"),
        RectF::new(inner_x0, lay.card_sys.y0 + 11.0, inner_x1, lay.card_sys.y0 + 33.0),
        st.fonts.title,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        tr("开机自动启动 AutoLumi", "Start AutoLumi with Windows"),
        RectF::new(inner_x0, lay.autostart_toggle.y0 - 4.0, lay.autostart_label.x0 - 8.0, lay.autostart_toggle.y1 + 4.0),
        st.fonts.body,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if st.autostart { tr("开", "On") } else { tr("关", "Off") },
        lay.autostart_label,
        st.fonts.body,
        if st.autostart { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );

    let sun = &st.sun_times;
    let sr = format!("{:02}:{:02}", sun.sunrise / 60, sun.sunrise % 60);
    let ss = format!("{:02}:{:02}", sun.sunset / 60, sun.sunset % 60);
    let sun_text = if crate::i18n::is_zh() {
        if !crate::sun::has_saved_location() || sun.estimated {
            format!("今日估算：日出 {sr} · 日落 {ss}")
        } else if let Some(city) = &sun.city {
            format!("{city}：日出 {sr} · 日落 {ss}")
        } else {
            format!("今日日出 {sr} · 日落 {ss}")
        }
    } else if !crate::sun::has_saved_location() || sun.estimated {
        format!("Estimated: {sr} / {ss}")
    } else if let Some(city) = &sun.city {
        format!("{city}: {sr} / {ss}")
    } else {
        format!("Sunrise {sr} · Sunset {ss}")
    };
    draw_str(dc, &sun_text, lay.sun_status, st.fonts.small, p.sub, DT_LEFT | DT_END_ELLIPSIS, s);
    let btn_lbl = if st.sun_loading {
        tr("定位中…", "Detecting…")
    } else {
        tr("重新定位", "Relocate")
    };
    draw_str(
        dc,
        btn_lbl,
        lay.sun_refresh_btn,
        st.fonts.small,
        if st.sun_loading { p.sub } else { p.text },
        DT_CENTER,
        s,
    );
}
