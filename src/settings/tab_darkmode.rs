//! Tab 2: Automatic Dark Mode settings.

use windows::Win32::Graphics::Gdi::*;

use super::widgets::*;
use super::{Focus, Hit, WinState};
use crate::gfx::Canvas;
use crate::i18n::{is_zh, tr};

pub struct DarkModeLayout {
    pub card1: RectF,
    pub card1_div_y: f32,
    pub toggle: RectF,
    pub toggle_label: RectF,
    pub mode_well: RectF,
    pub modes: [RectF; 2],
    // Fixed mode controls
    pub light_hour: RectF,
    pub light_colon: RectF,
    pub light_min: RectF,
    pub dark_hour: RectF,
    pub dark_colon: RectF,
    pub dark_min: RectF,
    // Sun mode controls
    pub sr_dec: RectF,
    pub sr_val: RectF,
    pub sr_inc: RectF,
    pub sr_eff: RectF,
    pub ss_dec: RectF,
    pub ss_val: RectF,
    pub ss_inc: RectF,
    pub ss_eff: RectF,
    // Card 2: Scope & Defer
    pub card2: RectF,
    pub card2_div_y: f32,
    pub apps_toggle: RectF,
    pub apps_label: RectF,
    pub sys_toggle: RectF,
    pub sys_label: RectF,
    pub defer_toggle: RectF,
    pub defer_label: RectF,
    pub bottom_y: f32,
}

impl DarkModeLayout {
    pub fn compute(y0: f32) -> Self {
        let cx0 = PAD;
        let cx1 = WIN_W - PAD;
        let inner_x0 = cx0 + CARD_PAD;
        let inner_x1 = cx1 - CARD_PAD;

        let card1_div_y = y0 + 54.0;
        let toggle = RectF::new(inner_x1 - 40.0, y0 + 17.0, inner_x1, y0 + 37.0);
        let toggle_label = RectF::new(toggle.x0 - 34.0, y0 + 17.0, toggle.x0 - 8.0, y0 + 37.0);

        let mut y = card1_div_y + 12.0;
        let mode_well = RectF::new(inner_x0 + 132.0, y, inner_x1, y + 28.0);
        let mw = (mode_well.w() - 6.0) / 2.0;
        let modes = std::array::from_fn(|i| {
            let x0 = mode_well.x0 + 3.0 + i as f32 * mw;
            RectF::new(x0, mode_well.y0 + 3.0, x0 + mw, mode_well.y1 - 3.0)
        });
        y += 38.0;

        // Fixed time rows
        let pill_x0 = inner_x1 - 70.0;
        let light_hour = RectF::new(pill_x0, y + 4.0, pill_x0 + 30.0, y + 30.0);
        let light_colon = RectF::new(light_hour.x1, y + 4.0, light_hour.x1 + 10.0, y + 30.0);
        let light_min = RectF::new(light_colon.x1, y + 4.0, light_colon.x1 + 30.0, y + 30.0);

        // Sun offset row 1
        let sr_eff = RectF::new(inner_x1 - 62.0, y + 4.0, inner_x1, y + 30.0);
        let sr_inc = RectF::new(sr_eff.x0 - 30.0, y + 4.0, sr_eff.x0 - 6.0, y + 30.0);
        let sr_val = RectF::new(sr_inc.x0 - 66.0, y + 4.0, sr_inc.x0 - 4.0, y + 30.0);
        let sr_dec = RectF::new(sr_val.x0 - 28.0, y + 4.0, sr_val.x0 - 4.0, y + 30.0);
        y += 36.0;

        let dark_hour = RectF::new(pill_x0, y + 4.0, pill_x0 + 30.0, y + 30.0);
        let dark_colon = RectF::new(dark_hour.x1, y + 4.0, dark_hour.x1 + 10.0, y + 30.0);
        let dark_min = RectF::new(dark_colon.x1, y + 4.0, dark_colon.x1 + 30.0, y + 30.0);

        let ss_eff = RectF::new(inner_x1 - 62.0, y + 4.0, inner_x1, y + 30.0);
        let ss_inc = RectF::new(ss_eff.x0 - 30.0, y + 4.0, ss_eff.x0 - 6.0, y + 30.0);
        let ss_val = RectF::new(ss_inc.x0 - 66.0, y + 4.0, ss_inc.x0 - 4.0, y + 30.0);
        let ss_dec = RectF::new(ss_val.x0 - 28.0, y + 4.0, ss_val.x0 - 4.0, y + 30.0);
        y += 36.0 + 10.0;

        let card1 = RectF::new(cx0, y0, cx1, y);

        // Card 2: Scope & Defer
        y += 12.0;
        let c2_y0 = y;
        let card2_div_y = c2_y0 + 42.0;
        y = card2_div_y + 10.0;

        let apps_toggle = RectF::new(inner_x1 - 40.0, y + 5.0, inner_x1, y + 25.0);
        let apps_label = RectF::new(apps_toggle.x0 - 34.0, y + 5.0, apps_toggle.x0 - 8.0, y + 25.0);
        y += 32.0;

        let sys_toggle = RectF::new(inner_x1 - 40.0, y + 5.0, inner_x1, y + 25.0);
        let sys_label = RectF::new(sys_toggle.x0 - 34.0, y + 5.0, sys_toggle.x0 - 8.0, y + 25.0);
        y += 32.0;

        let defer_toggle = RectF::new(inner_x1 - 40.0, y + 5.0, inner_x1, y + 25.0);
        let defer_label = RectF::new(defer_toggle.x0 - 34.0, y + 5.0, defer_toggle.x0 - 8.0, y + 25.0);
        y += 32.0 + 10.0;

        let card2 = RectF::new(cx0, c2_y0, cx1, y);

        Self {
            card1,
            card1_div_y,
            toggle,
            toggle_label,
            mode_well,
            modes,
            light_hour,
            light_colon,
            light_min,
            dark_hour,
            dark_colon,
            dark_min,
            sr_dec,
            sr_val,
            sr_inc,
            sr_eff,
            ss_dec,
            ss_val,
            ss_inc,
            ss_eff,
            card2,
            card2_div_y,
            apps_toggle,
            apps_label,
            sys_toggle,
            sys_label,
            defer_toggle,
            defer_label,
            bottom_y: y,
        }
    }

    pub fn hit_test(&self, lx: f32, ly: f32, use_sun: bool) -> Hit {
        if self.toggle.contains(lx, ly) || self.toggle_label.contains(lx, ly) {
            return Hit::DmToggle;
        }
        for (i, r) in self.modes.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::DmMode(i);
            }
        }
        if !use_sun {
            if self.light_hour.contains(lx, ly) {
                return Hit::DmLightHour;
            }
            if self.light_min.contains(lx, ly) {
                return Hit::DmLightMin;
            }
            if self.dark_hour.contains(lx, ly) {
                return Hit::DmDarkHour;
            }
            if self.dark_min.contains(lx, ly) {
                return Hit::DmDarkMin;
            }
        } else {
            if self.sr_dec.contains(lx, ly) {
                return Hit::DmSunriseDec;
            }
            if self.sr_val.contains(lx, ly) {
                return Hit::DmSunriseVal;
            }
            if self.sr_inc.contains(lx, ly) {
                return Hit::DmSunriseInc;
            }
            if self.ss_dec.contains(lx, ly) {
                return Hit::DmSunsetDec;
            }
            if self.ss_val.contains(lx, ly) {
                return Hit::DmSunsetVal;
            }
            if self.ss_inc.contains(lx, ly) {
                return Hit::DmSunsetInc;
            }
        }
        if self.apps_toggle.contains(lx, ly) || self.apps_label.contains(lx, ly) {
            return Hit::DmAppsToggle;
        }
        if self.sys_toggle.contains(lx, ly) || self.sys_label.contains(lx, ly) {
            return Hit::DmSystemToggle;
        }
        if self.defer_toggle.contains(lx, ly) || self.defer_label.contains(lx, ly) {
            return Hit::DmDeferToggle;
        }
        Hit::None
    }
}

pub fn draw_shapes(st: &WinState, cv: &mut Canvas, lay: &DarkModeLayout) {
    let p = &st.pal;
    let s = st.scale();
    let dm = &st.dm;

    draw_card(cv, lay.card1, Some(lay.card1_div_y), p, s);
    draw_toggle(
        cv,
        lay.toggle,
        dm.enabled,
        st.hover == Hit::DmToggle,
        st.pressed == Hit::DmToggle,
        p,
        s,
    );

    let sel_mode = Some(if dm.use_sun { 1 } else { 0 });
    let hover_mode = match st.hover {
        Hit::DmMode(i) => Some(i),
        _ => None,
    };
    draw_segment_group(cv, lay.mode_well, &lay.modes, sel_mode, hover_mode, p, s);

    if !dm.use_sun {
        for (rect, hit, focused) in [
            (lay.light_hour, Hit::DmLightHour, matches!(st.focus, Focus::DmLightHour(_))),
            (lay.light_min, Hit::DmLightMin, matches!(st.focus, Focus::DmLightMin(_))),
            (lay.dark_hour, Hit::DmDarkHour, matches!(st.focus, Focus::DmDarkHour(_))),
            (lay.dark_min, Hit::DmDarkMin, matches!(st.focus, Focus::DmDarkMin(_))),
        ] {
            draw_pill(cv, rect, 5.0, st.hover == hit, focused, p, s);
        }
    } else {
        for (r, h) in [
            (lay.sr_dec, Hit::DmSunriseDec),
            (lay.sr_inc, Hit::DmSunriseInc),
            (lay.ss_dec, Hit::DmSunsetDec),
            (lay.ss_inc, Hit::DmSunsetInc),
        ] {
            draw_button(cv, r, st.hover == h, st.pressed == h, false, p, s);
        }
        draw_pill(cv, lay.sr_val, 5.0, st.hover == Hit::DmSunriseVal, false, p, s);
        draw_pill(cv, lay.ss_val, 5.0, st.hover == Hit::DmSunsetVal, false, p, s);
    }

    draw_card(cv, lay.card2, Some(lay.card2_div_y), p, s);
    draw_toggle(
        cv,
        lay.apps_toggle,
        dm.apply_apps,
        st.hover == Hit::DmAppsToggle,
        st.pressed == Hit::DmAppsToggle,
        p,
        s,
    );
    draw_toggle(
        cv,
        lay.sys_toggle,
        dm.apply_system,
        st.hover == Hit::DmSystemToggle,
        st.pressed == Hit::DmSystemToggle,
        p,
        s,
    );
    draw_toggle(
        cv,
        lay.defer_toggle,
        dm.defer_in_games,
        st.hover == Hit::DmDeferToggle,
        st.pressed == Hit::DmDeferToggle,
        p,
        s,
    );
}

fn fmt_offset(off: i16) -> String {
    if is_zh() {
        if off > 0 {
            format!("+{off} 分")
        } else if off < 0 {
            format!("{off} 分")
        } else {
            "0 分".to_string()
        }
    } else if off > 0 {
        format!("+{off}m")
    } else {
        format!("{off}m")
    }
}

pub unsafe fn draw_texts(st: &WinState, dc: HDC, lay: &DarkModeLayout) {
    let p = &st.pal;
    let s = st.scale();
    let dm = &st.dm;
    let inner_x0 = lay.card1.x0 + CARD_PAD;
    let inner_x1 = lay.card1.x1 - CARD_PAD;

    draw_str(
        dc,
        tr("自动深色模式", "Automatic dark mode"),
        RectF::new(inner_x0, lay.card1.y0 + 10.0, lay.toggle_label.x0, lay.card1.y0 + 30.0),
        st.fonts.title,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        tr("按时间或日出日落自动切换深浅色主题", "Automatically switch Light/Dark theme by time or sun"),
        RectF::new(inner_x0, lay.card1.y0 + 30.0, lay.toggle_label.x0, lay.card1.y0 + 47.0),
        st.fonts.small,
        p.sub,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if dm.enabled { tr("开", "On") } else { tr("关", "Off") },
        lay.toggle_label,
        st.fonts.body,
        if dm.enabled { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );

    let dim_t = if dm.enabled { 0.0 } else { 0.45 };
    let row_text = mix_rgb(p.text, p.card, dim_t);
    let row_sub = mix_rgb(p.sub, p.card, dim_t);

    draw_str(
        dc,
        tr("时间策略", "Schedule mode"),
        RectF::new(inner_x0, lay.mode_well.y0, lay.mode_well.x0 - 12.0, lay.mode_well.y1),
        st.fonts.body,
        row_text,
        DT_LEFT,
        s,
    );
    let mode_labels = [tr("固定时间", "Fixed time"), tr("跟随日出日落", "Sunrise / sunset")];
    for (i, r) in lay.modes.iter().enumerate() {
        let selected = (i == 1) == dm.use_sun;
        let font = if selected { st.fonts.bold_sm } else { st.fonts.small };
        let col = if selected { p.text } else { p.sub };
        draw_str(dc, mode_labels[i], *r, font, col, DT_CENTER, s);
    }

    if !dm.use_sun {
        draw_str(
            dc,
            tr("浅色模式开始时间", "Switch to Light at"),
            RectF::new(inner_x0, lay.light_hour.y0, lay.light_hour.x0 - 12.0, lay.light_hour.y1),
            st.fonts.body,
            row_text,
            DT_LEFT,
            s,
        );
        draw_str(
            dc,
            tr("深色模式开始时间", "Switch to Dark at"),
            RectF::new(inner_x0, lay.dark_hour.y0, lay.dark_hour.x0 - 12.0, lay.dark_hour.y1),
            st.fonts.body,
            row_text,
            DT_LEFT,
            s,
        );

        let lh = match &st.focus {
            Focus::DmLightHour(b) if !b.is_empty() => b.clone(),
            _ => format!("{:02}", dm.light_min / 60),
        };
        let lm = match &st.focus {
            Focus::DmLightMin(b) if !b.is_empty() => b.clone(),
            _ => format!("{:02}", dm.light_min % 60),
        };
        let dh = match &st.focus {
            Focus::DmDarkHour(b) if !b.is_empty() => b.clone(),
            _ => format!("{:02}", dm.dark_min / 60),
        };
        let dm_str = match &st.focus {
            Focus::DmDarkMin(b) if !b.is_empty() => b.clone(),
            _ => format!("{:02}", dm.dark_min % 60),
        };

        let lh_c = if matches!(st.focus, Focus::DmLightHour(_)) { p.accent } else { row_text };
        let lm_c = if matches!(st.focus, Focus::DmLightMin(_)) { p.accent } else { row_text };
        let dh_c = if matches!(st.focus, Focus::DmDarkHour(_)) { p.accent } else { row_text };
        let dm_c = if matches!(st.focus, Focus::DmDarkMin(_)) { p.accent } else { row_text };

        draw_str(dc, &lh, lay.light_hour, st.fonts.bold_sm, lh_c, DT_CENTER, s);
        draw_str(dc, ":", lay.light_colon, st.fonts.bold_sm, row_sub, DT_CENTER, s);
        draw_str(dc, &lm, lay.light_min, st.fonts.bold_sm, lm_c, DT_CENTER, s);

        draw_str(dc, &dh, lay.dark_hour, st.fonts.bold_sm, dh_c, DT_CENTER, s);
        draw_str(dc, ":", lay.dark_colon, st.fonts.bold_sm, row_sub, DT_CENTER, s);
        draw_str(dc, &dm_str, lay.dark_min, st.fonts.bold_sm, dm_c, DT_CENTER, s);
    } else {
        let (eff_l, eff_d) = dm.effective_times(&st.sun_times);
        draw_str(
            dc,
            tr("日出偏移（浅色）", "Sunrise offset (Light)"),
            RectF::new(inner_x0, lay.sr_dec.y0, lay.sr_dec.x0 - 8.0, lay.sr_dec.y1),
            st.fonts.body,
            row_text,
            DT_LEFT,
            s,
        );
        draw_str(
            dc,
            tr("日落偏移（深色）", "Sunset offset (Dark)"),
            RectF::new(inner_x0, lay.ss_dec.y0, lay.ss_dec.x0 - 8.0, lay.ss_dec.y1),
            st.fonts.body,
            row_text,
            DT_LEFT,
            s,
        );

        draw_str(dc, "-", lay.sr_dec, st.fonts.bold_sm, p.text, DT_CENTER, s);
        draw_str(dc, &fmt_offset(dm.sunrise_offset), lay.sr_val, st.fonts.small, row_text, DT_CENTER, s);
        draw_str(dc, "+", lay.sr_inc, st.fonts.bold_sm, p.text, DT_CENTER, s);
        draw_str(dc, &format!("-> {:02}:{:02}", eff_l / 60, eff_l % 60), lay.sr_eff, st.fonts.small, row_sub, DT_RIGHT, s);

        draw_str(dc, "-", lay.ss_dec, st.fonts.bold_sm, p.text, DT_CENTER, s);
        draw_str(dc, &fmt_offset(dm.sunset_offset), lay.ss_val, st.fonts.small, row_text, DT_CENTER, s);
        draw_str(dc, "+", lay.ss_inc, st.fonts.bold_sm, p.text, DT_CENTER, s);
        draw_str(dc, &format!("-> {:02}:{:02}", eff_d / 60, eff_d % 60), lay.ss_eff, st.fonts.small, row_sub, DT_RIGHT, s);
    }

    // Card 2
    draw_str(
        dc,
        tr("切换作用域与保护", "Scope & protection"),
        RectF::new(inner_x0, lay.card2.y0 + 11.0, inner_x1, lay.card2.y0 + 33.0),
        st.fonts.title,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        tr("应用主题（Apps）", "Switch Windows apps theme"),
        RectF::new(inner_x0, lay.apps_toggle.y0 - 4.0, lay.apps_label.x0 - 8.0, lay.apps_toggle.y1 + 4.0),
        st.fonts.body,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if dm.apply_apps { tr("开", "On") } else { tr("关", "Off") },
        lay.apps_label,
        st.fonts.body,
        if dm.apply_apps { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );

    draw_str(
        dc,
        tr("系统与任务栏（System）", "Switch system & taskbar theme"),
        RectF::new(inner_x0, lay.sys_toggle.y0 - 4.0, lay.sys_label.x0 - 8.0, lay.sys_toggle.y1 + 4.0),
        st.fonts.body,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if dm.apply_system { tr("开", "On") } else { tr("关", "Off") },
        lay.sys_label,
        st.fonts.body,
        if dm.apply_system { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );

    draw_str(
        dc,
        tr("全屏游戏时延迟切换", "Defer switching during full-screen games"),
        RectF::new(inner_x0, lay.defer_toggle.y0 - 4.0, lay.defer_label.x0 - 8.0, lay.defer_toggle.y1 + 4.0),
        st.fonts.body,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if dm.defer_in_games { tr("开", "On") } else { tr("关", "Off") },
        lay.defer_label,
        st.fonts.body,
        if dm.defer_in_games { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );
}
