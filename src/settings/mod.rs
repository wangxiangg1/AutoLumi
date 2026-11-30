//! Pure self-drawn Windows 11 Fluent Design Settings window (3-tab modular layout).

mod tab_brightness;
mod tab_darkmode;
mod tab_general;
pub(crate) mod widgets;

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use self::tab_brightness::BrightnessLayout;
use self::tab_darkmode::DarkModeLayout;
use self::tab_general::GeneralLayout;
use self::widgets::*;
use crate::darkmode::DarkModeConfig;
use crate::gfx::Canvas;
use crate::i18n::{is_zh, tr};
use crate::schedule::{Rule, Schedule, FADE_OPTIONS};
use crate::shortcuts::{
    Hotkeys, HOTKEYF_ALT, HOTKEYF_CONTROL, HOTKEYF_EXT, HOTKEYF_SHIFT, POPUP_NEVER, STEPS,
};
use crate::sun::SunTimes;
use crate::{autostart_enabled, colorref, Theme};

/// Posted by the unified settings window to its owner; `wParam` is 1 for Save.
pub const WM_SETTINGS: u32 = WM_APP + 4;
const WM_SUN_RESULT: u32 = WM_APP + 10;

const CLASS: PCWSTR = w!("AutoLumi.Settings");
const WM_MOUSELEAVE: u32 = 0x02A3;
pub const MAX_RULES: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Brightness = 0,
    DarkMode = 1,
    General = 2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    None,
    Tab(usize),
    SchedToggle,
    RuleHour(usize),
    RuleMin(usize),
    RuleSlider(usize),
    RuleDelete(usize),
    AddRule,
    SunTimes,
    Fade(usize),
    DmToggle,
    DmMode(usize),
    DmLightHour,
    DmLightMin,
    DmDarkHour,
    DmDarkMin,
    DmSunriseDec,
    DmSunriseVal,
    DmSunriseInc,
    DmSunsetDec,
    DmSunsetVal,
    DmSunsetInc,
    DmAppsToggle,
    DmSystemToggle,
    DmDeferToggle,
    HotkeyUp,
    HotkeyUpClear,
    HotkeyDown,
    HotkeyDownClear,
    Step(usize),
    Popup(usize),
    AutostartToggle,
    SunRefresh,
    Save,
    Cancel,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Focus {
    None,
    RuleHour(usize, String),
    RuleMin(usize, String),
    DmLightHour(String),
    DmLightMin(String),
    DmDarkHour(String),
    DmDarkMin(String),
    HotkeyUp,
    HotkeyDown,
}

enum TabLayout {
    Brightness(BrightnessLayout),
    DarkMode(DarkModeLayout),
    General(GeneralLayout),
}

struct FrameLayout {
    tab_well: RectF,
    tabs: [RectF; 3],
    body: TabLayout,
    error_box: Option<RectF>,
    btn_cancel: RectF,
    btn_save: RectF,
    total_h: f32,
}

impl FrameLayout {
    fn compute(tab: Tab, rule_count: usize, has_error: bool) -> Self {
        let tab_well = RectF::new(PAD, 12.0, WIN_W - PAD, 44.0);
        let tw = (tab_well.w() - 6.0) / 3.0;
        let tabs = std::array::from_fn(|i| {
            let x0 = tab_well.x0 + 3.0 + i as f32 * tw;
            RectF::new(x0, tab_well.y0 + 3.0, x0 + tw, tab_well.y1 - 3.0)
        });

        let body_y0 = 56.0;
        let (body, mut y) = match tab {
            Tab::Brightness => {
                let l = BrightnessLayout::compute(body_y0, rule_count);
                let by = l.bottom_y;
                (TabLayout::Brightness(l), by)
            }
            Tab::DarkMode => {
                let l = DarkModeLayout::compute(body_y0);
                let by = l.bottom_y;
                (TabLayout::DarkMode(l), by)
            }
            Tab::General => {
                let l = GeneralLayout::compute(body_y0);
                let by = l.bottom_y;
                (TabLayout::General(l), by)
            }
        };

        y += 12.0;
        let error_box = if has_error {
            let r = RectF::new(PAD, y, WIN_W - PAD, y + 32.0);
            y += 32.0 + 10.0;
            Some(r)
        } else {
            None
        };

        let btn_save = RectF::new(WIN_W - PAD - 92.0, y, WIN_W - PAD, y + 32.0);
        let btn_cancel = RectF::new(btn_save.x0 - 8.0 - 92.0, y, btn_save.x0 - 8.0, y + 32.0);
        y += 32.0 + 14.0;

        Self {
            tab_well,
            tabs,
            body,
            error_box,
            btn_cancel,
            btn_save,
            total_h: y,
        }
    }
}

pub struct Banner {
    pub is_error: bool,
    pub text: String,
}

pub struct WinState {
    pub owner: HWND,
    pub hwnd: HWND,
    pub dpi: u32,
    pub face: PCWSTR,
    pub theme: Theme,
    pub pal: Palette,
    pub fonts: Fonts,
    pub active_tab: Tab,
    pub sched_enabled: bool,
    pub rules: Vec<Rule>,
    pub fade_secs: u32,
    pub dm: DarkModeConfig,
    pub hk_up: u32,
    pub hk_down: u32,
    pub step: u32,
    pub popup: u32,
    pub autostart: bool,
    pub hover: Hit,
    pub pressed: Hit,
    pub drag_rule: Option<usize>,
    pub focus: Focus,
    pub banner: Option<Banner>,
    pub sun_loading: bool,
    pub sun_times: SunTimes,
    pub tracking: bool,
}

impl WinState {
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }

    fn layout(&self) -> FrameLayout {
        FrameLayout::compute(self.active_tab, self.rules.len(), self.banner.is_some())
    }

    pub fn invalidate(&self) {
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
        self.sun_times = sun.clone();
        self.commit_time_focus();
        if self.active_tab == Tab::Brightness {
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

    fn switch_tab(&mut self, idx: usize) {
        let next = match idx {
            0 => Tab::Brightness,
            1 => Tab::DarkMode,
            _ => Tab::General,
        };
        if next != self.active_tab {
            self.commit_time_focus();
            self.focus = Focus::None;
            self.drag_rule = None;
            self.active_tab = next;
            self.clear_banner();
            self.resize_to_fit();
            self.invalidate();
        }
    }

    fn hit_test(&self, lx: f32, ly: f32) -> Hit {
        let lay = self.layout();
        for (i, r) in lay.tabs.iter().enumerate() {
            if r.contains(lx, ly) {
                return Hit::Tab(i);
            }
        }
        let body_hit = match &lay.body {
            TabLayout::Brightness(b) => b.hit_test(lx, ly),
            TabLayout::DarkMode(d) => d.hit_test(lx, ly, self.dm.use_sun),
            TabLayout::General(g) => g.hit_test(lx, ly, self.hk_up, self.hk_down),
        };
        if body_hit != Hit::None {
            return body_hit;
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
        let TabLayout::Brightness(b) = &lay.body else { return };
        let Some(rg) = b.rules.get(i) else { return };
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
                    r.minutes = h.min(23) * 60 + (r.minutes % 60);
                }
            }
            Focus::RuleMin(i, buf) => {
                if let (Some(r), Ok(m)) = (self.rules.get_mut(i), buf.parse::<u16>()) {
                    r.minutes = (r.minutes / 60) * 60 + m.min(59);
                }
            }
            Focus::DmLightHour(buf) => {
                if let Ok(h) = buf.parse::<u16>() {
                    self.dm.light_min = h.min(23) * 60 + (self.dm.light_min % 60);
                }
            }
            Focus::DmLightMin(buf) => {
                if let Ok(m) = buf.parse::<u16>() {
                    self.dm.light_min = (self.dm.light_min / 60) * 60 + m.min(59);
                }
            }
            Focus::DmDarkHour(buf) => {
                if let Ok(h) = buf.parse::<u16>() {
                    self.dm.dark_min = h.min(23) * 60 + (self.dm.dark_min % 60);
                }
            }
            Focus::DmDarkMin(buf) => {
                if let Ok(m) = buf.parse::<u16>() {
                    self.dm.dark_min = (self.dm.dark_min / 60) * 60 + m.min(59);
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

    fn build_result(&mut self) -> std::result::Result<(Hotkeys, Schedule, DarkModeConfig, bool), String> {
        self.commit_time_focus();
        let mut rules = self.rules.clone();
        rules.sort_by_key(|r| r.minutes);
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
        if self.dm.enabled && !self.dm.apply_apps && !self.dm.apply_system {
            return Err(tr(
                "启用自动深色时，请至少开启「应用主题」或「系统与任务栏」之一。",
                "Enable at least one target (Apps or System) for Dark Mode.",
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
        Ok((hk, sched, self.dm, self.autostart))
    }

    fn post_done(&self, save: bool) {
        unsafe {
            let _ = PostMessageW(self.owner, WM_SETTINGS, WPARAM(if save { 1 } else { 0 }), LPARAM(0));
        }
    }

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

    fn draw_shapes(&self, cv: &mut Canvas, lay: &FrameLayout) {
        let p = &self.pal;
        let s = self.scale();
        let px = |v: f32| v * s;
        let stroke = (1.0 * s).max(1.0);

        cv.clear(p.bg);

        let hover_tab = match self.hover {
            Hit::Tab(i) => Some(i),
            _ => None,
        };
        draw_segment_group(cv, lay.tab_well, &lay.tabs, Some(self.active_tab as usize), hover_tab, p, s);

        match &lay.body {
            TabLayout::Brightness(b) => tab_brightness::draw_shapes(self, cv, b),
            TabLayout::DarkMode(d) => tab_darkmode::draw_shapes(self, cv, d),
            TabLayout::General(g) => tab_general::draw_shapes(self, cv, g),
        }

        if let (Some(eb), Some(b)) = (lay.error_box, &self.banner) {
            let (fill, border) = if b.is_error {
                (p.danger_bg, p.danger_border)
            } else {
                (mix_rgb(p.card, p.accent, 0.12), mix_rgb(p.card_border, p.accent, 0.35))
            };
            cv.rrect_stroke(px(eb.x0), px(eb.y0), px(eb.x1), px(eb.y1), px(6.0), stroke, fill, border);
        }

        draw_button(cv, lay.btn_cancel, self.hover == Hit::Cancel, self.pressed == Hit::Cancel, false, p, s);
        draw_button(cv, lay.btn_save, self.hover == Hit::Save, self.pressed == Hit::Save, true, p, s);
    }

    fn draw_texts(&self, dc: HDC, lay: &FrameLayout) {
        let p = &self.pal;
        let s = self.scale();
        unsafe {
            SetBkMode(dc, TRANSPARENT);
            let tab_titles = [
                tr("定时亮度", "Brightness"),
                tr("自动深色", "Dark Mode"),
                tr("快捷键与通用", "General"),
            ];
            for (i, r) in lay.tabs.iter().enumerate() {
                let selected = i == self.active_tab as usize;
                let font = if selected { self.fonts.bold_sm } else { self.fonts.body };
                let col = if selected { p.text } else { p.sub };
                draw_str(dc, tab_titles[i], *r, font, col, DT_CENTER, s);
            }

            match &lay.body {
                TabLayout::Brightness(b) => tab_brightness::draw_texts(self, dc, b),
                TabLayout::DarkMode(d) => tab_darkmode::draw_texts(self, dc, d),
                TabLayout::General(g) => tab_general::draw_texts(self, dc, g),
            }

            if let (Some(eb), Some(b)) = (lay.error_box, &self.banner) {
                let tr_rect = RectF::new(eb.x0 + 12.0, eb.y0, eb.x1 - 12.0, eb.y1);
                let col = if b.is_error { p.danger } else { p.text };
                draw_str(dc, &b.text, tr_rect, self.fonts.small, col, DT_LEFT | DT_END_ELLIPSIS, s);
            }

            draw_str(dc, tr("取消", "Cancel"), lay.btn_cancel, self.fonts.body, p.text, DT_CENTER, s);
            draw_str(dc, tr("保存", "Save"), lay.btn_save, self.fonts.bold_sm, p.accent_text, DT_CENTER, s);
        }
    }
}

pub struct SettingsWindow {
    pub hwnd: HWND,
    icon: HICON,
}

impl SettingsWindow {
    pub fn open(
        owner: HWND,
        hk: Hotkeys,
        sched: &Schedule,
        dm: DarkModeConfig,
        font_face: PCWSTR,
        icon: HICON,
    ) -> Option<Self> {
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
            let lay = FrameLayout::compute(Tab::Brightness, rules.len(), false);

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
                active_tab: Tab::Brightness,
                sched_enabled: sched.enabled,
                rules,
                fade_secs: sched.fade_secs,
                dm,
                hk_up: hk.up,
                hk_down: hk.down,
                step: hk.step,
                popup: hk.popup.min(POPUP_NEVER),
                autostart: autostart_enabled(),
                hover: Hit::None,
                pressed: Hit::None,
                drag_rule: None,
                focus: Focus::None,
                banner: None,
                sun_loading: false,
                sun_times: crate::sun::today_local(),
                tracking: false,
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);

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

    pub fn read(&self) -> std::result::Result<(Hotkeys, Schedule, DarkModeConfig, bool), String> {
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
                Hit::DmLightHour => {
                    st.commit_time_focus();
                    st.focus = Focus::DmLightHour(String::new());
                    st.invalidate();
                }
                Hit::DmLightMin => {
                    st.commit_time_focus();
                    st.focus = Focus::DmLightMin(String::new());
                    st.invalidate();
                }
                Hit::DmDarkHour => {
                    st.commit_time_focus();
                    st.focus = Focus::DmDarkHour(String::new());
                    st.invalidate();
                }
                Hit::DmDarkMin => {
                    st.commit_time_focus();
                    st.focus = Focus::DmDarkMin(String::new());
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
                        Hit::Tab(i) => st.switch_tab(i),
                        Hit::SchedToggle => st.sched_enabled = !st.sched_enabled,
                        Hit::RuleDelete(i) => st.delete_rule(i),
                        Hit::AddRule => st.add_rule(),
                        Hit::SunTimes | Hit::SunRefresh => st.start_sun_detect(),
                        Hit::Fade(i) => st.fade_secs = FADE_OPTIONS[i],
                        Hit::DmToggle => st.dm.enabled = !st.dm.enabled,
                        Hit::DmMode(i) => {
                            let use_sun = i == 1;
                            st.dm.use_sun = use_sun;
                            if use_sun && !crate::sun::has_saved_location() {
                                st.start_sun_detect();
                            }
                        }
                        Hit::DmSunriseDec => st.dm.sunrise_offset = (st.dm.sunrise_offset - 15).clamp(-120, 120),
                        Hit::DmSunriseInc => st.dm.sunrise_offset = (st.dm.sunrise_offset + 15).clamp(-120, 120),
                        Hit::DmSunsetDec => st.dm.sunset_offset = (st.dm.sunset_offset - 15).clamp(-120, 120),
                        Hit::DmSunsetInc => st.dm.sunset_offset = (st.dm.sunset_offset + 15).clamp(-120, 120),
                        Hit::DmAppsToggle => st.dm.apply_apps = !st.dm.apply_apps,
                        Hit::DmSystemToggle => st.dm.apply_system = !st.dm.apply_system,
                        Hit::DmDeferToggle => st.dm.defer_in_games = !st.dm.defer_in_games,
                        Hit::HotkeyUpClear => st.hk_up = 0,
                        Hit::HotkeyDownClear => st.hk_down = 0,
                        Hit::Step(i) => st.step = STEPS[i],
                        Hit::Popup(i) => st.popup = i as u32,
                        Hit::AutostartToggle => st.autostart = !st.autostart,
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
                Hit::DmLightHour => {
                    let hh = ((st.dm.light_min / 60) as i32 + step_dir).rem_euclid(24) as u16;
                    st.dm.light_min = hh * 60 + (st.dm.light_min % 60);
                    st.invalidate();
                }
                Hit::DmLightMin => {
                    let inc = if GetKeyState(VK_SHIFT.0 as i32) < 0 { 1 } else { 5 };
                    let mm = ((st.dm.light_min % 60) as i32 + step_dir * inc).rem_euclid(60) as u16;
                    st.dm.light_min = (st.dm.light_min / 60) * 60 + mm;
                    st.invalidate();
                }
                Hit::DmDarkHour => {
                    let hh = ((st.dm.dark_min / 60) as i32 + step_dir).rem_euclid(24) as u16;
                    st.dm.dark_min = hh * 60 + (st.dm.dark_min % 60);
                    st.invalidate();
                }
                Hit::DmDarkMin => {
                    let inc = if GetKeyState(VK_SHIFT.0 as i32) < 0 { 1 } else { 5 };
                    let mm = ((st.dm.dark_min % 60) as i32 + step_dir * inc).rem_euclid(60) as u16;
                    st.dm.dark_min = (st.dm.dark_min / 60) * 60 + mm;
                    st.invalidate();
                }
                Hit::DmSunriseVal => {
                    let inc = if GetKeyState(VK_SHIFT.0 as i32) < 0 { 1 } else { 5 };
                    st.dm.sunrise_offset = (st.dm.sunrise_offset + (step_dir * inc) as i16).clamp(-120, 120);
                    st.invalidate();
                }
                Hit::DmSunsetVal => {
                    let inc = if GetKeyState(VK_SHIFT.0 as i32) < 0 { 1 } else { 5 };
                    st.dm.sunset_offset = (st.dm.sunset_offset + (step_dir * inc) as i16).clamp(-120, 120);
                    st.invalidate();
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = (w.0 & 0xFFFF) as u32;
            st.clear_banner();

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

            match st.focus.clone() {
                Focus::RuleHour(i, mut buf) => match vk {
                    0x26 | 0x28 => {
                        let d = if vk == 0x26 { 1 } else { -1 };
                        if let Some(r) = st.rules.get_mut(i) {
                            let hh = ((r.minutes / 60) as i32 + d).rem_euclid(24) as u16;
                            r.minutes = hh * 60 + (r.minutes % 60);
                        }
                        st.focus = Focus::RuleHour(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x08 => {
                        buf.pop();
                        st.focus = Focus::RuleHour(i, buf);
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x09 | 0x27 => {
                        st.commit_time_focus();
                        st.focus = Focus::RuleMin(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x0D | 0x1B => {
                        st.commit_time_focus();
                        st.invalidate();
                        return LRESULT(0);
                    }
                    _ => {}
                },
                Focus::RuleMin(i, mut buf) => match vk {
                    0x26 | 0x28 => {
                        let d = if vk == 0x26 { 1 } else { -1 };
                        if let Some(r) = st.rules.get_mut(i) {
                            let mm = ((r.minutes % 60) as i32 + d).rem_euclid(60) as u16;
                            r.minutes = (r.minutes / 60) * 60 + mm;
                        }
                        st.focus = Focus::RuleMin(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x08 => {
                        buf.pop();
                        st.focus = Focus::RuleMin(i, buf);
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x25 => {
                        st.commit_time_focus();
                        st.focus = Focus::RuleHour(i, String::new());
                        st.invalidate();
                        return LRESULT(0);
                    }
                    0x0D | 0x1B => {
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
                        Focus::DmLightHour(mut buf) => {
                            if buf.len() >= 2 { buf.clear(); }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let Ok(h) = buf.parse::<u16>() {
                                    st.dm.light_min = h.min(23) * 60 + (st.dm.light_min % 60);
                                }
                                st.focus = Focus::DmLightMin(String::new());
                            } else {
                                st.focus = Focus::DmLightHour(buf);
                            }
                            st.invalidate();
                            return LRESULT(0);
                        }
                        Focus::DmLightMin(mut buf) => {
                            if buf.len() >= 2 { buf.clear(); }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let Ok(m) = buf.parse::<u16>() {
                                    st.dm.light_min = (st.dm.light_min / 60) * 60 + m.min(59);
                                }
                                st.focus = Focus::None;
                            } else {
                                st.focus = Focus::DmLightMin(buf);
                            }
                            st.invalidate();
                            return LRESULT(0);
                        }
                        Focus::DmDarkHour(mut buf) => {
                            if buf.len() >= 2 { buf.clear(); }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let Ok(h) = buf.parse::<u16>() {
                                    st.dm.dark_min = h.min(23) * 60 + (st.dm.dark_min % 60);
                                }
                                st.focus = Focus::DmDarkMin(String::new());
                            } else {
                                st.focus = Focus::DmDarkHour(buf);
                            }
                            st.invalidate();
                            return LRESULT(0);
                        }
                        Focus::DmDarkMin(mut buf) => {
                            if buf.len() >= 2 { buf.clear(); }
                            buf.push(c);
                            if buf.len() == 2 {
                                if let Ok(m) = buf.parse::<u16>() {
                                    st.dm.dark_min = (st.dm.dark_min / 60) * 60 + m.min(59);
                                }
                                st.focus = Focus::None;
                            } else {
                                st.focus = Focus::DmDarkMin(buf);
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
