//! Lightweight system-language detection (Chinese vs English).
//! Override via `AUTOLUMI_LANG=zh` or `AUTOLUMI_LANG=en` for testing.

use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

static IS_ZH: OnceLock<bool> = OnceLock::new();

pub fn is_zh() -> bool {
    *IS_ZH.get_or_init(|| {
        if let Ok(v) = std::env::var("AUTOLUMI_LANG") {
            let v = v.to_ascii_lowercase();
            if v.starts_with("zh") {
                return true;
            }
            if v.starts_with("en") {
                return false;
            }
        }
        // Primary language ID 0x04 is LANG_CHINESE.
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        (lang_id & 0x03FF) == 0x04
    })
}

#[inline]
pub fn tr(zh: &'static str, en: &'static str) -> &'static str {
    if is_zh() { zh } else { en }
}
