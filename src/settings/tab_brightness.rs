//! Tab 1: Scheduled brightness rules, sunrise/sunset quick-fill, and fade duration.

use windows::Win32::Graphics::Gdi::*;

use super::widgets::*;
use super::{Focus, Hit, WinState, MAX_RULES};
use crate::gfx::Canvas;
use crate::i18n::{is_zh, tr};
use crate::schedule::FADE_OPTIONS;

const RULE_ROW_H: f32 = 38.0;

pub struct RuleGeo {
    pub hour: RectF,
    pub colon: RectF,
    pub min: RectF,
    pub sun_cx: f32,
    pub slider: RectF,
    pub val: RectF,
    pub del: RectF,
    pub cy: f32,
}

pub struct BrightnessLayout {
    pub card: RectF,
    pub div_y: f32,
    pub toggle: RectF,
    pub toggle_label: RectF,
    pub rules: Vec<RuleGeo>,
    pub empty_rules: Option<RectF>,
    pub add_btn: Option<RectF>,
    pub sun_btn: RectF,
    pub add_hint: RectF,
    pub fade_div_y: f32,
    pub fade_well: RectF,
    pub fades: [RectF; 5],
    pub bottom_y: f32,
}

impl BrightnessLayout {
    pub fn compute(y0: f32, rule_count: usize) -> Self {
        let cx0 = PAD;
        let cx1 = WIN_W - PAD;
        let inner_x0 = cx0 + CARD_PAD;
        let inner_x1 = cx1 - CARD_PAD;

        let div_y = y0 + 54.0;
        let toggle = RectF::new(inner_x1 - 40.0, y0 + 17.0, inner_x1, y0 + 37.0);
        let toggle_label = RectF::new(toggle.x0 - 34.0, y0 + 17.0, toggle.x0 - 8.0, y0 + 37.0);

        let mut y = div_y + 10.0;
        let mut rules = Vec::with_capacity(rule_count);
        let empty_rules = if rule_count == 0 {
            let r = RectF::new(inner_x0, y, inner_x1, y + 36.0);
            y += 42.0;
            Some(r)
        } else {
            for _ in 0..rule_count {
                let cy = y + RULE_ROW_H * 0.5;
                let pill_y0 = cy - 13.0;
                let pill_y1 = cy + 13.0;
                let hour = RectF::new(inner_x0, pill_y0, inner_x0 + 30.0, pill_y1);
                let colon = RectF::new(hour.x1, pill_y0, hour.x1 + 10.0, pill_y1);
                let min = RectF::new(colon.x1, pill_y0, colon.x1 + 30.0, pill_y1);
                let sun_cx = min.x1 + 19.0;
                let del_x0 = inner_x1 - 24.0;
                let val_x0 = del_x0 - 44.0;
                let slider_x0 = sun_cx + 15.0;
                let slider_x1 = val_x0 - 6.0;
                let slider = RectF::new(slider_x0, cy - 12.0, slider_x1, cy + 12.0);
                let val = RectF::new(val_x0, pill_y0, del_x0 - 4.0, pill_y1);
                let del = RectF::new(del_x0, cy - 12.0, inner_x1, cy + 12.0);
                rules.push(RuleGeo { hour, colon, min, sun_cx, slider, val, del, cy });
                y += RULE_ROW_H;
            }
            None
        };

        y += 6.0;
        let add_btn = if rule_count < MAX_RULES {
            Some(RectF::new(inner_x0, y, inner_x0 + 96.0, y + 28.0))
        } else {
            None
        };
        let sun_x0 = if add_btn.is_some() { inner_x0 + 104.0 } else { inner_x0 };
        let sun_btn = RectF::new(sun_x0, y, sun_x0 + 98.0, y + 28.0);
        let add_hint = RectF::new(sun_btn.x1 + 8.0, y, inner_x1, y + 28.0);
        y += 28.0 + 12.0;

        let fade_div_y = y;
        y += 10.0;
        let fade_well = RectF::new(inner_x0 + 94.0, y, inner_x1, y + 28.0);
        let fw = (fade_well.w() - 6.0) / 5.0;
        let fades = std::array::from_fn(|i| {
            let x0 = fade_well.x0 + 3.0 + i as f32 * fw;
            RectF::new(x0, fade_well.y0 + 3.0, x0 + fw, fade_well.y1 - 3.0)
        });
        y += 28.0 + 14.0;

        let card = RectF::new(cx0, y0, cx1, y);
        Self {
            card,
            div_y,
            toggle,
            toggle_label,
            rules,
            empty_rules,
            add_btn,
            sun_btn,
            add_hint,
            fade_div_y,
            fade_well,
            fades,
            bottom_y: y,
        }
    }

    pub fn hit_test(&self, lx: f32, ly: f32) -> Hit {
        if self.toggle.contains(lx, ly) || self.toggle_label.contains(lx, ly) {
            return Hit::SchedToggle;
        }
        for (i, rg) in self.rules.iter().enumerate() {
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
        if let Some(add) = self.add_btn {
            if add.contains(lx, ly) {
                return Hit::AddRule;
            }
        }
        if self.sun_btn.contains(lx, ly) {
            return Hit::SunTimes;
        }
        for (i, r) in self.fades.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Fade(i);
            }
        }
        Hit::None
    }
}

fn fade_label(secs: u32) -> String {
    if secs == 0 {
        tr("即时", "Instant").to_string()
    } else if is_zh() {
        format!("{secs}秒")
    } else {
        format!("{secs}s")
    }
}

pub fn draw_shapes(st: &WinState, cv: &mut Canvas, lay: &BrightnessLayout) {
    let p = &st.pal;
    let s = st.scale();
    let px = |v: f32| v * s;
    let stroke = (1.0 * s).max(1.0);

    draw_card(cv, lay.card, Some(lay.div_y), p, s);
    draw_toggle(
        cv,
        lay.toggle,
        st.sched_enabled,
        st.hover == Hit::SchedToggle,
        st.pressed == Hit::SchedToggle,
        p,
        s,
    );

    let dim_t = if st.sched_enabled { 0.0 } else { 0.45 };
    for (i, rg) in lay.rules.iter().enumerate() {
        let rule = st.rules[i];

        for (is_hour, rect, hit_kind) in [
            (true, rg.hour, Hit::RuleHour(i)),
            (false, rg.min, Hit::RuleMin(i)),
        ] {
            let focused = match &st.focus {
                Focus::RuleHour(idx, _) => is_hour && *idx == i,
                Focus::RuleMin(idx, _) => !is_hour && *idx == i,
                _ => false,
            };
            draw_pill(cv, rect, 5.0, st.hover == hit_kind, focused, p, s);
        }

        let v = rule.brightness as f32 / 100.0;
        let sun_col = mix_rgb(p.sub, p.card, dim_t);
        cv.sun(px(rg.sun_cx), px(rg.cy), px(15.0), v, sun_col);

        draw_slider(
            cv,
            rg.slider,
            rg.cy,
            v,
            dim_t,
            st.drag_rule == Some(i),
            st.hover == Hit::RuleSlider(i),
            p,
            s,
        );

        let del_hover = st.hover == Hit::RuleDelete(i);
        if del_hover {
            cv.rrect(px(rg.del.x0), px(rg.del.y0), px(rg.del.x1), px(rg.del.y1), px(5.0), p.danger_bg);
        }
        let x_col = if del_hover { p.danger } else { p.muted };
        let cx = px(rg.del.cx());
        let cy = px(rg.del.cy());
        let d = px(4.0);
        let lw = (0.85 * s).max(0.8);
        cv.line(cx - d, cy - d, cx + d, cy + d, lw, x_col);
        cv.line(cx + d, cy - d, cx - d, cy + d, lw, x_col);
    }

    if let Some(ab) = lay.add_btn {
        draw_button(cv, ab, st.hover == Hit::AddRule, st.pressed == Hit::AddRule, false, p, s);
        let cx = px(ab.x0 + 15.0);
        let cy = px(ab.cy());
        let d = px(4.0);
        let lw = (0.85 * s).max(0.8);
        cv.line(cx - d, cy, cx + d, cy, lw, p.accent);
        cv.line(cx, cy - d, cx, cy + d, lw, p.accent);
    }

    let sb = lay.sun_btn;
    draw_button(
        cv,
        sb,
        !st.sun_loading && st.hover == Hit::SunTimes,
        st.sun_loading || st.pressed == Hit::SunTimes,
        false,
        p,
        s,
    );
    cv.sun(
        px(sb.x0 + 16.0),
        px(sb.cy()),
        px(13.0),
        if st.sun_loading { 0.35 } else { 0.85 },
        p.accent,
    );

    cv.hline(
        px(lay.card.x0 + 1.0).round() as i32,
        px(lay.card.x1 - 1.0).round() as i32,
        px(lay.fade_div_y).round() as i32,
        p.divider,
    );
    let sel_fade = FADE_OPTIONS.iter().position(|&v| v == st.fade_secs);
    let hover_fade = match st.hover {
        Hit::Fade(i) => Some(i),
        _ => None,
    };
    let _ = stroke;
    draw_segment_group(cv, lay.fade_well, &lay.fades, sel_fade, hover_fade, p, s);
}

pub unsafe fn draw_texts(st: &WinState, dc: HDC, lay: &BrightnessLayout) {
    let p = &st.pal;
    let s = st.scale();
    let inner_x0 = lay.card.x0 + CARD_PAD;

    draw_str(
        dc,
        tr("定时自动调节", "Scheduled brightness"),
        RectF::new(inner_x0, lay.card.y0 + 10.0, lay.toggle_label.x0, lay.card.y0 + 30.0),
        st.fonts.title,
        p.text,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        tr("按设定时间自动切换所有显示器亮度", "Automatically adjust all displays by time of day"),
        RectF::new(inner_x0, lay.card.y0 + 30.0, lay.toggle_label.x0, lay.card.y0 + 47.0),
        st.fonts.small,
        p.sub,
        DT_LEFT,
        s,
    );
    draw_str(
        dc,
        if st.sched_enabled { tr("开", "On") } else { tr("关", "Off") },
        lay.toggle_label,
        st.fonts.body,
        if st.sched_enabled { p.text } else { p.sub },
        DT_RIGHT,
        s,
    );

    let dim_t = if st.sched_enabled { 0.0 } else { 0.45 };
    let row_text = mix_rgb(p.text, p.card, dim_t);
    let row_sub = mix_rgb(p.sub, p.card, dim_t);

    if let Some(er) = lay.empty_rules {
        draw_str(
            dc,
            tr("暂无定时规则，点击下方添加", "No rules yet — add one below"),
            er,
            st.fonts.body,
            p.muted,
            DT_CENTER,
            s,
        );
    } else {
        for (i, rg) in lay.rules.iter().enumerate() {
            let rule = st.rules[i];
            let h_str = match &st.focus {
                Focus::RuleHour(idx, buf) if *idx == i => {
                    if buf.is_empty() {
                        format!("{:02}", rule.minutes / 60)
                    } else {
                        buf.clone()
                    }
                }
                _ => format!("{:02}", rule.minutes / 60),
            };
            let m_str = match &st.focus {
                Focus::RuleMin(idx, buf) if *idx == i => {
                    if buf.is_empty() {
                        format!("{:02}", rule.minutes % 60)
                    } else {
                        buf.clone()
                    }
                }
                _ => format!("{:02}", rule.minutes % 60),
            };
            let h_col = if matches!(st.focus, Focus::RuleHour(idx, _) if idx == i) {
                p.accent
            } else {
                row_text
            };
            let m_col = if matches!(st.focus, Focus::RuleMin(idx, _) if idx == i) {
                p.accent
            } else {
                row_text
            };
            draw_str(dc, &h_str, rg.hour, st.fonts.bold_sm, h_col, DT_CENTER, s);
            draw_str(dc, ":", rg.colon, st.fonts.bold_sm, row_sub, DT_CENTER, s);
            draw_str(dc, &m_str, rg.min, st.fonts.bold_sm, m_col, DT_CENTER, s);

            let pct = format!("{}%", rule.brightness);
            draw_str(dc, &pct, rg.val, st.fonts.body, row_text, DT_RIGHT, s);
        }
    }

    if let Some(ab) = lay.add_btn {
        draw_str(
            dc,
            tr("添加规则", "Add rule"),
            RectF::new(ab.x0 + 25.0, ab.y0, ab.x1 - 6.0, ab.y1),
            st.fonts.body,
            p.text,
            DT_LEFT,
            s,
        );
    }
    let sun_lbl = if st.sun_loading {
        tr("获取中…", "Detecting…")
    } else {
        tr("日出日落", "Sun times")
    };
    draw_str(
        dc,
        sun_lbl,
        RectF::new(lay.sun_btn.x0 + 27.0, lay.sun_btn.y0, lay.sun_btn.x1 - 6.0, lay.sun_btn.y1),
        st.fonts.body,
        if st.sun_loading { p.sub } else { p.text },
        DT_LEFT,
        s,
    );
    draw_str(dc, tr("滚轮或点击调时间", "Click or scroll time"), lay.add_hint, st.fonts.small, p.muted, DT_RIGHT, s);

    let fade_lbl_r = RectF::new(inner_x0, lay.fade_well.y0, lay.fade_well.x0 - 12.0, lay.fade_well.y1);
    draw_str(dc, tr("平滑过渡", "Transition"), fade_lbl_r, st.fonts.body, p.text, DT_LEFT, s);
    for (i, r) in lay.fades.iter().enumerate() {
        let selected = FADE_OPTIONS[i] == st.fade_secs;
        let lbl = fade_label(FADE_OPTIONS[i]);
        let font = if selected { st.fonts.bold_sm } else { st.fonts.small };
        let col = if selected { p.text } else { p.sub };
        draw_str(dc, &lbl, *r, font, col, DT_CENTER, s);
    }
}
