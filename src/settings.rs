//! Unified Windows 11 card-style Settings window (Schedule + Keyboard Shortcuts).

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::schedule::{parse_rules, Schedule};
use crate::shortcuts::{Hotkeys, DEFAULT_STEP, POPUP_EXCEPT_GAMES, POPUP_LABELS, POPUP_NEVER, STEPS};

/// Posted by the unified settings window to its owner; `wParam` is 1 for Save.
pub const WM_SETTINGS: u32 = WM_APP + 4;

const CLASS: PCWSTR = w!("AutoLumi.Settings");
const HKM_SETHOTKEY: u32 = WM_USER + 1;
const HKM_GETHOTKEY: u32 = WM_USER + 2;

const ID_OK: usize = 1;
const ID_CANCEL: usize = 2;
const ID_ENABLE_SCHED: usize = 101;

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

struct WinState {
    owner: HWND,
    dpi: u32,
    bg_brush: HBRUSH,
    card_brush: HBRUSH,
    border_pen: HPEN,
}

pub struct SettingsWindow {
    pub hwnd: HWND,
    enable_chk: HWND,
    rules_edit: HWND,
    up: HWND,
    down: HWND,
    step: HWND,
    popup: HWND,
    font: HFONT,
    title_font: HFONT,
    icon: HICON,
}

impl SettingsWindow {
    pub fn open(owner: HWND, hk: Hotkeys, sched: &Schedule, font_face: PCWSTR, icon: HICON) -> Option<Self> {
        unsafe {
            let hinst = HINSTANCE::from(GetModuleHandleW(None).ok()?);
            let bg_brush = CreateSolidBrush(COLORREF(0x00F3F3F3));
            let card_brush = CreateSolidBrush(COLORREF(0x00FFFFFF));
            let border_pen = CreatePen(PS_SOLID, 1, COLORREF(0x00E5E5E5));

            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: bg_brush,
                lpszClassName: CLASS,
                ..Default::default()
            };
            RegisterClassExW(&wc);

            let icc = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_HOTKEY_CLASS | ICC_STANDARD_CLASSES,
            };
            let _ = InitCommonControlsEx(&icc);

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
                right: s(432),
                bottom: s(452),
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
                w!("AutoLumi – 设置"),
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

            let state = Box::into_raw(Box::new(WinState {
                owner,
                dpi,
                bg_brush,
                card_brush,
                border_pen,
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);

            // Soft light Mica-like title bar on Windows 11.
            let dark = BOOL::from(false);
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const c_void, 4);

            let font = crate::ui_font(s(12), font_face);
            let title_font = CreateFontW(
                -s(13),
                0,
                0,
                0,
                FW_SEMIBOLD.0 as i32,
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

            let child = |ex: u32, class: PCWSTR, text: PCWSTR, style: u32, id: usize, x: i32, y: i32, cw: i32, ch: i32, f: HFONT| {
                let c = CreateWindowExW(
                    WINDOW_EX_STYLE(ex),
                    class,
                    text,
                    WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE,
                    s(x),
                    s(y),
                    s(cw),
                    s(ch),
                    hwnd,
                    HMENU(id as *mut c_void),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                SendMessageW(c, WM_SETFONT, WPARAM(f.0 as usize), LPARAM(1));
                c
            };

            let tab = WS_TABSTOP.0;

            // ---- Card 1: Scheduled brightness (y: 14..196) ----
            child(0, w!("STATIC"), w!("定时自动调节"), 0, 0, 30, 26, 200, 20, title_font);
            let enable_chk = child(
                0,
                w!("BUTTON"),
                w!("启用定时亮度调节"),
                tab | BS_AUTOCHECKBOX_STYLE,
                ID_ENABLE_SCHED,
                30,
                52,
                360,
                22,
                font,
            );
            SendMessageW(
                enable_chk,
                BM_SETCHECK_MSG,
                WPARAM(if sched.enabled { BST_CHECKED_VAL } else { BST_UNCHECKED_VAL }),
                LPARAM(0),
            );
            child(
                0,
                w!("STATIC"),
                w!("规则（每行一条，24小时制，如 08:00 = 80）："),
                0,
                0,
                30,
                80,
                360,
                18,
                font,
            );
            let rules_edit = child(
                WS_EX_CLIENTEDGE.0,
                w!("EDIT"),
                w!(""),
                tab | WS_VSCROLL.0 | ES_MULTILINE_STYLE | ES_AUTOVSCROLL_STYLE | ES_WANTRETURN_STYLE,
                20,
                30,
                104,
                372,
                76,
                font,
            );
            let initial: Vec<u16> = sched.format_rules().encode_utf16().chain(Some(0)).collect();
            let _ = SetWindowTextW(rules_edit, PCWSTR(initial.as_ptr()));

            // ---- Card 2: Keyboard shortcuts (y: 210..392) ----
            child(0, w!("STATIC"), w!("全局快捷键（点击输入框按键，退格键清除）"), 0, 0, 30, 222, 360, 20, title_font);
            child(0, w!("STATIC"), w!("增加亮度"), 0, 0, 30, 254, 120, 20, font);
            let up = child(WS_EX_CLIENTEDGE.0, w!("msctls_hotkey32"), w!(""), tab, 10, 160, 250, 242, 24, font);
            child(0, w!("STATIC"), w!("降低亮度"), 0, 0, 30, 288, 120, 20, font);
            let down = child(WS_EX_CLIENTEDGE.0, w!("msctls_hotkey32"), w!(""), tab, 11, 160, 284, 242, 24, font);
            child(0, w!("STATIC"), w!("每次调节幅度"), 0, 0, 30, 322, 120, 20, font);
            let list = tab | 0x0003 /* CBS_DROPDOWNLIST */ | WS_VSCROLL.0;
            let step = child(0, w!("COMBOBOX"), w!(""), list, 12, 160, 318, 110, 200, font);
            child(0, w!("STATIC"), w!("快捷键弹窗提示"), 0, 0, 30, 356, 120, 20, font);
            let popup = child(0, w!("COMBOBOX"), w!(""), list, 13, 160, 352, 242, 200, font);

            // ---- Footer buttons ----
            child(0, w!("BUTTON"), w!("保存"), tab | BS_DEFPUSHBUTTON_STYLE, ID_OK, 236, 408, 86, 28, font);
            child(0, w!("BUTTON"), w!("取消"), tab | BS_PUSHBUTTON_STYLE, ID_CANCEL, 330, 408, 86, 28, font);

            SendMessageW(up, HKM_SETHOTKEY, WPARAM(hk.up as usize), LPARAM(0));
            SendMessageW(down, HKM_SETHOTKEY, WPARAM(hk.down as usize), LPARAM(0));
            for v in STEPS {
                let label: Vec<u16> = format!("{v} %").encode_utf16().chain(Some(0)).collect();
                SendMessageW(step, CB_ADDSTRING, WPARAM(0), LPARAM(label.as_ptr() as isize));
            }
            let sel = STEPS.iter().position(|&v| v == hk.step).unwrap_or(2);
            SendMessageW(step, CB_SETCURSEL, WPARAM(sel), LPARAM(0));
            for text in POPUP_LABELS {
                let label: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                SendMessageW(popup, CB_ADDSTRING, WPARAM(0), LPARAM(label.as_ptr() as isize));
            }
            SendMessageW(popup, CB_SETCURSEL, WPARAM(hk.popup as usize), LPARAM(0));

            if !icon.is_invalid() {
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
                SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
            }
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);

            Some(Self {
                hwnd,
                enable_chk,
                rules_edit,
                up,
                down,
                step,
                popup,
                font,
                title_font,
                icon,
            })
        }
    }

    pub fn read(&self) -> std::result::Result<(Hotkeys, Schedule), String> {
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
            let sched = Schedule { enabled, rules };

            let get = |c: HWND| SendMessageW(c, HKM_GETHOTKEY, WPARAM(0), LPARAM(0)).0 as u32 & 0xFFFF;
            let sel = SendMessageW(self.step, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
            let step = usize::try_from(sel).ok().and_then(|i| STEPS.get(i).copied()).unwrap_or(DEFAULT_STEP);
            let popup = SendMessageW(self.popup, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
            let popup = u32::try_from(popup).ok().filter(|&p| p <= POPUP_NEVER).unwrap_or(POPUP_EXCEPT_GAMES);
            let hk = Hotkeys {
                up: get(self.up),
                down: get(self.down),
                step,
                popup,
            };

            Ok((hk, sched))
        }
    }

    pub fn error(&self, text: &str) {
        unsafe {
            MessageBoxW(self.hwnd, &HSTRING::from(text), w!("AutoLumi – 设置"), MB_OK | MB_ICONWARNING);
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
                let _ = DeleteObject(HGDIOBJ(st.bg_brush.0));
                let _ = DeleteObject(HGDIOBJ(st.card_brush.0));
                let _ = DeleteObject(HGDIOBJ(st.border_pen.0));
            }
            let _ = DeleteObject(HGDIOBJ(self.font.0));
            let _ = DeleteObject(HGDIOBJ(self.title_font.0));
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WinState;
    match msg {
        WM_PAINT if !ptr.is_null() => {
            let st = &*ptr;
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            FillRect(dc, &rc, st.bg_brush);

            let s = |v: i32| v * st.dpi as i32 / 96;
            let old_brush = SelectObject(dc, HGDIOBJ(st.card_brush.0));
            let old_pen = SelectObject(dc, HGDIOBJ(st.border_pen.0));
            let r = s(10);
            // Card 1: Schedule
            let _ = RoundRect(dc, s(16), s(14), s(416), s(196), r, r);
            // Card 2: Shortcuts
            let _ = RoundRect(dc, s(16), s(210), s(416), s(392), r, r);
            SelectObject(dc, old_brush);
            SelectObject(dc, old_pen);

            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN if !ptr.is_null() => {
            let st = &*ptr;
            let dc = HDC(w.0 as *mut c_void);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x001A1A1A));
            return LRESULT(st.card_brush.0 as isize);
        }
        WM_COMMAND if !ptr.is_null() => {
            let id = w.0 & 0xFFFF;
            if id == ID_OK || id == ID_CANCEL {
                let _ = PostMessageW((*ptr).owner, WM_SETTINGS, WPARAM(if id == ID_OK { 1 } else { 0 }), LPARAM(0));
                return LRESULT(0);
            }
        }
        WM_CLOSE if !ptr.is_null() => {
            let _ = PostMessageW((*ptr).owner, WM_SETTINGS, WPARAM(0), LPARAM(0));
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
