//! Time-based brightness scheduling and its native Win32 settings window.
//!
//! Stored in `HKCU\Software\BrightnessTray`:
//! - `ScheduleEnabled` (REG_DWORD): 0 or 1
//! - `ScheduleRules`   (REG_SZ):    lines of `HH:MM = 0-100`

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Posted by the schedule window to its owner; `wParam` is 1 for Save.
pub const WM_SCHEDULE: u32 = WM_APP + 6;

const KEY: PCWSTR = w!("Software\\BrightnessTray");
const CLASS: PCWSTR = w!("BrightnessTray.Schedule");
const DEFAULT_RULES: &str = "08:00 = 80\r\n22:00 = 30";

const ID_OK: usize = 1;
const ID_CANCEL: usize = 2;
const ID_ENABLE: usize = 101;

const BM_GETCHECK_MSG: u32 = 0x00F0;
const BM_SETCHECK_MSG: u32 = 0x00F1;
const BST_CHECKED_VAL: usize = 1;
const BST_UNCHECKED_VAL: usize = 0;

const BS_AUTOCHECKBOX_STYLE: u32 = 0x0003;
const BS_DEFPUSHBUTTON_STYLE: u32 = 0x0001;
const BS_PUSHBUTTON_STYLE: u32 = 0x0000;
const ES_MULTILINE_STYLE: u32 = 0x0004;
const ES_AUTOVSCROLL_STYLE: u32 = 0x0040;
const ES_WANTRETURN_STYLE: u32 = 0x1000;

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
        let enabled = reg_get_dword(w!("ScheduleEnabled")).unwrap_or(0) != 0;
        let raw = reg_get_sz(w!("ScheduleRules")).unwrap_or_else(|| DEFAULT_RULES.to_string());
        let rules = parse_rules(&raw).unwrap_or_else(|_| parse_rules(DEFAULT_RULES).unwrap_or_default());
        let fade_secs = reg_get_dword(w!("ScheduleFadeSecs"))
            .filter(|v| FADE_OPTIONS.contains(v))
            .unwrap_or(DEFAULT_FADE);
        Self { enabled, rules, fade_secs }
    }

    pub fn save(&self) {
        reg_set_dword(w!("ScheduleEnabled"), if self.enabled { 1 } else { 0 });
        reg_set_sz(w!("ScheduleRules"), &self.format_rules());
        reg_set_dword(w!("ScheduleFadeSecs"), self.fade_secs);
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

fn reg_get_dword(name: PCWSTR) -> Option<u32> {
    let mut v = 0u32;
    let mut n = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as *mut c_void),
            Some(&mut n),
        )
        .ok()
        .ok()?;
    }
    Some(v)
}

fn reg_set_dword(name: PCWSTR, v: u32) {
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            REG_DWORD.0,
            Some(&v as *const _ as *const c_void),
            4,
        );
    }
}

fn reg_get_sz(name: PCWSTR) -> Option<String> {
    let mut n = 0u32;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, KEY, name, RRF_RT_REG_SZ, None, None, Some(&mut n))
            .ok()
            .ok()?;
        if n < 2 {
            return None;
        }
        let mut buf = vec![0u16; (n as usize + 1) / 2];
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut n),
        )
        .ok()
        .ok()?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

fn reg_set_sz(name: PCWSTR, val: &str) {
    let wide: Vec<u16> = val.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            REG_SZ.0,
            Some(wide.as_ptr() as *const c_void),
            (wide.len() * 2) as u32,
        );
    }
}

/// The "Schedule" settings window.
pub struct ScheduleWindow {
    pub hwnd: HWND,
    enable_chk: HWND,
    rules_edit: HWND,
    font: HFONT,
    icon: HICON,
}

impl ScheduleWindow {
    pub fn open(owner: HWND, sched: &Schedule, font_face: PCWSTR, icon: HICON) -> Option<Self> {
        unsafe {
            let hinst = HINSTANCE::from(GetModuleHandleW(None).ok()?);
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as isize as *mut c_void),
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
            let s = |v: i32| v * dpi as i32 / 96;

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: s(380),
                bottom: s(260),
            };
            let _ = AdjustWindowRectExForDpi(&mut rc, style, false, WINDOW_EX_STYLE(0), dpi);
            let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
            let wa = mi.rcWork;
            let (x, y) = (
                wa.left + (wa.right - wa.left - w) / 2,
                wa.top + (wa.bottom - wa.top - h) / 2,
            );

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                w!("亮度调节 – 定时设置"),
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
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, owner.0 as isize);

            if !icon.is_invalid() {
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
            }

            let font = CreateFontW(
                -s(14),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                0,
                font_face,
            );
            let set_font = |ctl: HWND| {
                SendMessageW(ctl, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
            };

            let enable_chk = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("BUTTON"),
                w!("启用定时自动调节亮度"),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX_STYLE),
                s(16),
                s(14),
                s(348),
                s(24),
                hwnd,
                HMENU(ID_ENABLE as *mut c_void),
                hinst,
                None,
            )
            .ok()?;
            set_font(enable_chk);
            SendMessageW(
                enable_chk,
                BM_SETCHECK_MSG,
                WPARAM(if sched.enabled { BST_CHECKED_VAL } else { BST_UNCHECKED_VAL }),
                LPARAM(0),
            );

            let lbl = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("定时规则（每行一条，24小时制，格式 HH:MM = 0-100）："),
                WS_CHILD | WS_VISIBLE,
                s(16),
                s(46),
                s(348),
                s(20),
                hwnd,
                None,
                hinst,
                None,
            )
            .ok()?;
            set_font(lbl);

            let rules_edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | WS_VSCROLL
                    | WINDOW_STYLE(ES_MULTILINE_STYLE | ES_AUTOVSCROLL_STYLE | ES_WANTRETURN_STYLE),
                s(16),
                s(70),
                s(348),
                s(128),
                hwnd,
                None,
                hinst,
                None,
            )
            .ok()?;
            set_font(rules_edit);
            let initial: Vec<u16> = sched.format_rules().encode_utf16().chain(Some(0)).collect();
            let _ = SetWindowTextW(rules_edit, PCWSTR(initial.as_ptr()));

            let ok_btn = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("BUTTON"),
                w!("保存"),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON_STYLE),
                s(204),
                s(212),
                s(76),
                s(28),
                hwnd,
                HMENU(ID_OK as *mut c_void),
                hinst,
                None,
            )
            .ok()?;
            set_font(ok_btn);

            let cancel_btn = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("BUTTON"),
                w!("取消"),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON_STYLE),
                s(288),
                s(212),
                s(76),
                s(28),
                hwnd,
                HMENU(ID_CANCEL as *mut c_void),
                hinst,
                None,
            )
            .ok()?;
            set_font(cancel_btn);

            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);

            Some(Self {
                hwnd,
                enable_chk,
                rules_edit,
                font,
                icon,
            })
        }
    }

    pub fn read(&self) -> std::result::Result<Schedule, String> {
        unsafe {
            let enabled = SendMessageW(self.enable_chk, BM_GETCHECK_MSG, WPARAM(0), LPARAM(0)).0 as usize
                == BST_CHECKED_VAL;
            let len = GetWindowTextLengthW(self.rules_edit) as usize;
            let mut buf = vec![0u16; len + 1];
            let got = GetWindowTextW(self.rules_edit, &mut buf) as usize;
            let text = String::from_utf16_lossy(&buf[..got]);
            let rules = parse_rules(&text)?;
            if enabled && rules.is_empty() {
                return Err("请至少添加一条定时规则（例如 08:00 = 80）。".into());
            }
            Ok(Schedule { enabled, rules, fade_secs: DEFAULT_FADE })
        }
    }

    pub fn error(&self, msg: &str) {
        let text: Vec<u16> = msg.encode_utf16().chain(Some(0)).collect();
        unsafe {
            MessageBoxW(
                self.hwnd,
                PCWSTR(text.as_ptr()),
                w!("亮度调节 – 定时设置"),
                MB_OK | MB_ICONWARNING,
            );
        }
    }
}

impl Drop for ScheduleWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            if !self.font.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(self.font.0));
            }
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = w.0 & 0xFFFF;
            if id == ID_OK || id == ID_CANCEL {
                let owner = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void);
                let _ = PostMessageW(owner, WM_SCHEDULE, WPARAM(if id == ID_OK { 1 } else { 0 }), LPARAM(0));
                return LRESULT(0);
            }
        }
        WM_CLOSE => {
            let owner = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void);
            let _ = PostMessageW(owner, WM_SCHEDULE, WPARAM(0), LPARAM(0));
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
