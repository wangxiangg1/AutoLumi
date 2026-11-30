//! Time-based brightness scheduling.
//!
//! Stored in `HKCU\Software\BrightnessTray`:
//! - `ScheduleEnabled`  (REG_DWORD): 0 or 1
//! - `ScheduleRules`    (REG_SZ):    lines of `HH:MM = 0-100`
//! - `ScheduleFadeSecs` (REG_DWORD): one of `FADE_OPTIONS`

use windows::core::*;
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::reg::{get_dword, get_sz, set_dword, set_sz, APP_KEY};

const DEFAULT_RULES: &str = "08:00 = 80\r\n22:00 = 30";

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    /// Minutes since midnight (0..1440).
    pub minutes: u16,
    /// Target brightness percentage (0..=100).
    pub brightness: u32,
}

pub const FADE_OPTIONS: [u32; 5] = [0, 5, 15, 30, 60];
pub const DEFAULT_FADE: u32 = 15;

#[derive(Clone, PartialEq, Eq)]
pub struct Schedule {
    pub enabled: bool,
    pub rules: Vec<Rule>,
    /// Transition duration in seconds (0 = instant switch).
    pub fade_secs: u32,
}

impl Schedule {
    pub fn load() -> Self {
        let enabled = get_dword(APP_KEY, w!("ScheduleEnabled")).unwrap_or(0) != 0;
        let raw = get_sz(APP_KEY, w!("ScheduleRules")).unwrap_or_else(|| DEFAULT_RULES.to_string());
        let rules = parse_rules(&raw).unwrap_or_else(|_| parse_rules(DEFAULT_RULES).unwrap_or_default());
        let fade_secs = get_dword(APP_KEY, w!("ScheduleFadeSecs"))
            .filter(|v| FADE_OPTIONS.contains(v))
            .unwrap_or(DEFAULT_FADE);
        Self { enabled, rules, fade_secs }
    }

    pub fn save(&self) {
        set_dword(APP_KEY, w!("ScheduleEnabled"), if self.enabled { 1 } else { 0 });
        set_sz(APP_KEY, w!("ScheduleRules"), &self.format_rules());
        set_dword(APP_KEY, w!("ScheduleFadeSecs"), self.fade_secs);
    }

    pub fn format_rules(&self) -> String {
        if self.rules.is_empty() {
            return DEFAULT_RULES.to_string();
        }
        self.rules
            .iter()
            .map(|r| format!("{:02}:{:02} = {}", r.minutes / 60, r.minutes % 60, r.brightness))
            .collect::<Vec<_>>()
            .join("\r\n")
    }

    /// Returns `(rule.minutes, rule.brightness)` for the active time slot right now.
    /// Wraps around midnight to the last rule of the previous day when `now` is
    /// earlier than the first rule of the day.
    pub fn current_target(&self) -> Option<(u16, u32)> {
        if !self.enabled || self.rules.is_empty() {
            return None;
        }
        let st = unsafe { GetLocalTime() };
        let now = st.wHour * 60 + st.wMinute;
        let chosen = self
            .rules
            .iter()
            .rfind(|r| r.minutes <= now)
            .or_else(|| self.rules.last())?;
        Some((chosen.minutes, chosen.brightness))
    }
}

pub fn parse_rules(text: &str) -> std::result::Result<Vec<Rule>, String> {
    let mut out: Vec<Rule> = Vec::new();
    for (idx, raw_line) in text.split(|c| c == '\n' || c == ';').enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let (time_part, val_part) = if let Some((a, b)) = line.split_once('=') {
            (a.trim(), b.trim())
        } else {
            let mut parts = line.split_whitespace();
            let a = parts.next().unwrap_or("");
            let b = parts.next().unwrap_or("");
            if parts.next().is_some() || b.is_empty() {
                return Err(format!("第 {} 行格式无效：'{}'。请使用 HH:MM = 0-100。", idx + 1, line));
            }
            (a, b)
        };

        let Some((h_str, m_str)) = time_part.split_once(':') else {
            return Err(format!("第 {} 行时间格式无效：'{}'。请使用 24 小时制 HH:MM。", idx + 1, time_part));
        };
        let hour: u16 = h_str
            .trim()
            .parse()
            .map_err(|_| format!("第 {} 行小时无效：'{}'。", idx + 1, h_str.trim()))?;
        let min: u16 = m_str
            .trim()
            .parse()
            .map_err(|_| format!("第 {} 行分钟无效：'{}'。", idx + 1, m_str.trim()))?;
        if hour >= 24 || min >= 60 {
            return Err(format!("第 {} 行时间 {:02}:{:02} 超出范围（00:00-23:59）。", idx + 1, hour, min));
        }

        let val_clean = val_part.trim_end_matches('%').trim();
        let brightness: u32 = val_clean
            .parse()
            .map_err(|_| format!("第 {} 行亮度值无效：'{}'。请填写 0-100。", idx + 1, val_part))?;
        if brightness > 100 {
            return Err(format!("第 {} 行亮度值 {} 超出范围（0-100）。", idx + 1, brightness));
        }

        let minutes = hour * 60 + min;
        if let Some(existing) = out.iter_mut().find(|r| r.minutes == minutes) {
            existing.brightness = brightness;
        } else {
            out.push(Rule { minutes, brightness });
        }
    }
    out.sort_by_key(|r| r.minutes);
    Ok(out)
}
