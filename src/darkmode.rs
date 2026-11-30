//! Automatic Windows Light/Dark mode scheduling and safe registry application.

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

use crate::reg::{get_dword, set_dword, APP_KEY};
use crate::sun::SunTimes;

const PERSONALIZE_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeSlot {
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ThemeApplyReq {
    pub slot: ThemeSlot,
    pub apply_apps: bool,
    pub apply_system: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DarkModeConfig {
    pub enabled: bool,
    pub use_sun: bool,
    pub light_min: u16,
    pub dark_min: u16,
    pub sunrise_offset: i16,
    pub sunset_offset: i16,
    pub apply_apps: bool,
    pub apply_system: bool,
    pub defer_in_games: bool,
}

impl Default for DarkModeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            use_sun: false,
            light_min: 7 * 60,
            dark_min: 19 * 60,
            sunrise_offset: 0,
            sunset_offset: 0,
            apply_apps: true,
            apply_system: true,
            defer_in_games: true,
        }
    }
}

impl DarkModeConfig {
    pub fn load() -> Self {
        let def = Self::default();
        let enabled = get_dword(APP_KEY, w!("DarkModeEnabled")).map(|v| v != 0).unwrap_or(def.enabled);
        let use_sun = get_dword(APP_KEY, w!("DarkModeUseSun")).map(|v| v != 0).unwrap_or(def.use_sun);
        let light_min = get_dword(APP_KEY, w!("DarkModeLightMin"))
            .filter(|&v| v < 1440)
            .map(|v| v as u16)
            .unwrap_or(def.light_min);
        let dark_min = get_dword(APP_KEY, w!("DarkModeDarkMin"))
            .filter(|&v| v < 1440)
            .map(|v| v as u16)
            .unwrap_or(def.dark_min);
        let sunrise_offset = get_dword(APP_KEY, w!("DarkModeSunriseOffset"))
            .map(|v| (v as i32).clamp(-120, 120) as i16)
            .unwrap_or(def.sunrise_offset);
        let sunset_offset = get_dword(APP_KEY, w!("DarkModeSunsetOffset"))
            .map(|v| (v as i32).clamp(-120, 120) as i16)
            .unwrap_or(def.sunset_offset);
        let apply_apps = get_dword(APP_KEY, w!("DarkModeApplyApps")).map(|v| v != 0).unwrap_or(def.apply_apps);
        let apply_system = get_dword(APP_KEY, w!("DarkModeApplySystem")).map(|v| v != 0).unwrap_or(def.apply_system);
        let defer_in_games = get_dword(APP_KEY, w!("DarkModeDeferInGames"))
            .map(|v| v != 0)
            .unwrap_or(def.defer_in_games);

        Self {
            enabled,
            use_sun,
            light_min,
            dark_min,
            sunrise_offset,
            sunset_offset,
            apply_apps,
            apply_system,
            defer_in_games,
        }
    }

    pub fn save(&self) {
        set_dword(APP_KEY, w!("DarkModeEnabled"), if self.enabled { 1 } else { 0 });
        set_dword(APP_KEY, w!("DarkModeUseSun"), if self.use_sun { 1 } else { 0 });
        set_dword(APP_KEY, w!("DarkModeLightMin"), self.light_min as u32);
        set_dword(APP_KEY, w!("DarkModeDarkMin"), self.dark_min as u32);
        set_dword(APP_KEY, w!("DarkModeSunriseOffset"), (self.sunrise_offset.clamp(-120, 120) as i32) as u32);
        set_dword(APP_KEY, w!("DarkModeSunsetOffset"), (self.sunset_offset.clamp(-120, 120) as i32) as u32);
        set_dword(APP_KEY, w!("DarkModeApplyApps"), if self.apply_apps { 1 } else { 0 });
        set_dword(APP_KEY, w!("DarkModeApplySystem"), if self.apply_system { 1 } else { 0 });
        set_dword(APP_KEY, w!("DarkModeDeferInGames"), if self.defer_in_games { 1 } else { 0 });
    }

    pub fn effective_times(&self, sun: &SunTimes) -> (u16, u16) {
        if self.use_sun {
            let light = (sun.sunrise as i32 + self.sunrise_offset as i32).rem_euclid(1440) as u16;
            let dark = (sun.sunset as i32 + self.sunset_offset as i32).rem_euclid(1440) as u16;
            (light, dark)
        } else {
            (self.light_min % 1440, self.dark_min % 1440)
        }
    }

    /// Computes whether `now_min` (0..1440) falls in the Light or Dark slot,
    /// handling midnight wrap-around cleanly.
    pub fn current_slot(&self, now_min: u16, sun: &SunTimes) -> ThemeSlot {
        let (light, dark) = self.effective_times(sun);
        if light == dark {
            return ThemeSlot::Light;
        }
        if light < dark {
            if now_min >= light && now_min < dark {
                ThemeSlot::Light
            } else {
                ThemeSlot::Dark
            }
        } else if now_min >= light || now_min < dark {
            ThemeSlot::Light
        } else {
            ThemeSlot::Dark
        }
    }
}

/// Reads the current Windows theme state for tray menu display.
pub fn current_system_is_dark() -> bool {
    get_dword(PERSONALIZE_KEY, w!("SystemUsesLightTheme"))
        .or_else(|| get_dword(PERSONALIZE_KEY, w!("AppsUseLightTheme")))
        == Some(0)
}

/// Applies Light/Dark mode in the background worker thread.
/// Deduplicates unchanged values, handles Win11 `ColorPrevalence`, and sends
/// a single non-blocking `WM_SETTINGCHANGE` broadcast only when something changed.
pub fn apply_theme(req: ThemeApplyReq) {
    if !req.apply_apps && !req.apply_system {
        return;
    }
    let want: u32 = match req.slot {
        ThemeSlot::Light => 1,
        ThemeSlot::Dark => 0,
    };

    let cur_apps = get_dword(PERSONALIZE_KEY, w!("AppsUseLightTheme"));
    let cur_sys = get_dword(PERSONALIZE_KEY, w!("SystemUsesLightTheme"));
    let cur_prev = get_dword(PERSONALIZE_KEY, w!("ColorPrevalence"));

    let need_apps = req.apply_apps && cur_apps != Some(want);
    let need_sys = req.apply_system && cur_sys != Some(want);
    let need_prev_clear = req.apply_system && req.slot == ThemeSlot::Light && cur_prev == Some(1);
    let need_prev_restore = req.apply_system
        && req.slot == ThemeSlot::Dark
        && get_dword(APP_KEY, w!("DarkSavedColorPrevalence")) == Some(1);

    if !need_apps && !need_sys && !need_prev_clear && !need_prev_restore {
        return;
    }

    if need_apps {
        set_dword(PERSONALIZE_KEY, w!("AppsUseLightTheme"), want);
    }
    if need_sys {
        set_dword(PERSONALIZE_KEY, w!("SystemUsesLightTheme"), want);
    }
    if need_prev_clear {
        set_dword(APP_KEY, w!("DarkSavedColorPrevalence"), 1);
        set_dword(PERSONALIZE_KEY, w!("ColorPrevalence"), 0);
    } else if need_prev_restore {
        set_dword(PERSONALIZE_KEY, w!("ColorPrevalence"), 1);
        set_dword(APP_KEY, w!("DarkSavedColorPrevalence"), 0);
    }

    let wide: Vec<u16> = "ImmersiveColorSet\0".encode_utf16().collect();
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(wide.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            5000,
            None,
        );
    }
}
