//! Global keyboard shortcuts for brighter / dimmer and full-screen game detection.
//!
//! Shortcuts use `RegisterHotKey`, so there is no keyboard hook and no cost
//! until one is pressed. They are stored in `HKCU\Software\BrightnessTray`
//! in the format of the common "hotkey" control: virtual-key code in the low
//! byte, `HOTKEYF_*` modifier flags in the next byte.

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};

use crate::reg::{get_dword, set_dword, APP_KEY};

pub const HK_UP: i32 = 1;
pub const HK_DOWN: i32 = 2;
pub const STEPS: [u32; 5] = [1, 2, 5, 10, 20];
pub const DEFAULT_STEP: u32 = 5;

/// When a shortcut shows the popup as feedback.
pub const POPUP_ALWAYS: u32 = 0;
/// Default: not while an exclusive full-screen game owns the display, which
/// would drop out of full screen (and often minimize) if a window appeared.
pub const POPUP_EXCEPT_GAMES: u32 = 1;
pub const POPUP_NEVER: u32 = 2;

pub(crate) const HOTKEYF_SHIFT: u32 = 0x1;
pub(crate) const HOTKEYF_CONTROL: u32 = 0x2;
pub(crate) const HOTKEYF_ALT: u32 = 0x4;
pub(crate) const HOTKEYF_EXT: u32 = 0x8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hotkeys {
    pub up: u32,
    pub down: u32,
    pub step: u32,
    pub popup: u32,
}

impl Hotkeys {
    pub fn load() -> Self {
        let step = get_dword(APP_KEY, w!("Step"))
            .filter(|s| STEPS.contains(s))
            .unwrap_or(DEFAULT_STEP);
        let popup = get_dword(APP_KEY, w!("Popup"))
            .filter(|&p| p <= POPUP_NEVER)
            .unwrap_or(POPUP_EXCEPT_GAMES);
        Self {
            up: get_dword(APP_KEY, w!("HotkeyUp")).unwrap_or(0) & 0xFFFF,
            down: get_dword(APP_KEY, w!("HotkeyDown")).unwrap_or(0) & 0xFFFF,
            step,
            popup,
        }
    }

    pub fn save(&self) {
        set_dword(APP_KEY, w!("HotkeyUp"), self.up);
        set_dword(APP_KEY, w!("HotkeyDown"), self.down);
        set_dword(APP_KEY, w!("Step"), self.step);
        set_dword(APP_KEY, w!("Popup"), self.popup);
    }

    /// Whether a shortcut press should show the popup right now.
    pub fn show_popup(&self) -> bool {
        match self.popup {
            POPUP_ALWAYS => true,
            POPUP_NEVER => false,
            _ => !fullscreen_game(),
        }
    }

    /// Registers both shortcuts, or neither if one is already taken.
    pub fn register(&self, hwnd: HWND) -> std::result::Result<(), String> {
        unregister(hwnd);
        for (id, hk) in [(HK_UP, self.up), (HK_DOWN, self.down)] {
            if vk(hk) == 0 {
                continue;
            }
            if unsafe { RegisterHotKey(hwnd, id, mods(hk), vk(hk)) }.is_err() {
                unregister(hwnd);
                return Err(if crate::i18n::is_zh() {
                    format!("{} 已被其他程序占用，请更换其他快捷键。", describe(hk))
                } else {
                    format!("{} is already in use by another app.", describe(hk))
                });
            }
        }
        Ok(())
    }

    /// Rejects combinations that would break normal typing.
    pub fn validate(&self) -> std::result::Result<(), String> {
        if vk(self.up) != 0 && vk(self.up) == vk(self.down) && flags(self.up) == flags(self.down) {
            return Err(crate::i18n::tr(
                "调亮和调暗请使用不同的快捷键。",
                "Brighter and dimmer must use different shortcuts.",
            )
            .into());
        }
        for hk in [self.up, self.down] {
            let v = vk(hk);
            let special = (0x70..=0x87).contains(&v) || v == 0x13 || v == 0x91; // F1–F24, Pause, Scroll Lock
            if v != 0 && flags(hk) & (HOTKEYF_CONTROL | HOTKEYF_ALT) == 0 && !special {
                return Err(if crate::i18n::is_zh() {
                    format!("{} 会影响其他程序的正常输入，请搭配 Ctrl 或 Alt 键使用。", describe(hk))
                } else {
                    format!("{} would interfere with typing; combine it with Ctrl or Alt.", describe(hk))
                });
            }
        }
        Ok(())
    }
}

/// True while an app runs Direct3D in exclusive full-screen mode: the same
/// signal Windows uses to hold back its own notifications during games.
/// Any window appearing over such an app makes it leave full screen.
pub fn fullscreen_game() -> bool {
    unsafe { SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN) }
}

pub fn unregister(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(hwnd, HK_UP);
        let _ = UnregisterHotKey(hwnd, HK_DOWN);
    }
}

fn vk(hk: u32) -> u32 {
    hk & 0xFF
}

fn flags(hk: u32) -> u32 {
    (hk >> 8) & 0xFF
}

fn mods(hk: u32) -> HOT_KEY_MODIFIERS {
    let f = flags(hk);
    let mut m = HOT_KEY_MODIFIERS(0);
    if f & HOTKEYF_SHIFT != 0 {
        m |= MOD_SHIFT;
    }
    if f & HOTKEYF_CONTROL != 0 {
        m |= MOD_CONTROL;
    }
    if f & HOTKEYF_ALT != 0 {
        m |= MOD_ALT;
    }
    m
}

/// "Ctrl + Alt + Up", as shown in the hotkey control.
pub(crate) fn describe(hk: u32) -> String {
    if vk(hk) == 0 {
        return String::new();
    }
    let f = flags(hk);
    let mut parts: Vec<String> = Vec::new();
    for (bit, name) in [(HOTKEYF_CONTROL, "Ctrl"), (HOTKEYF_ALT, "Alt"), (HOTKEYF_SHIFT, "Shift")] {
        if f & bit != 0 {
            parts.push(name.into());
        }
    }
    unsafe {
        let scan = MapVirtualKeyW(vk(hk), MAPVK_VK_TO_VSC) as i32;
        let ext = if f & HOTKEYF_EXT != 0 { 1 << 24 } else { 0 };
        let mut buf = [0u16; 64];
        let n = GetKeyNameTextW((scan << 16) | ext, &mut buf) as usize;
        parts.push(if n > 0 { String::from_utf16_lossy(&buf[..n]) } else { format!("Key {}", vk(hk)) });
    }
    parts.join(" + ")
}
