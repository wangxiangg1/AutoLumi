//! Minimal HKCU registry read/write helpers shared across modules.

use std::ffi::c_void;

use windows::core::*;
use windows::Win32::System::Registry::*;

pub const APP_KEY: PCWSTR = w!("Software\\BrightnessTray");

pub fn get_dword(sub: PCWSTR, name: PCWSTR) -> Option<u32> {
    let mut v = 0u32;
    let mut n = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub,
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

pub fn set_dword(sub: PCWSTR, name: PCWSTR, v: u32) {
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            sub,
            name,
            REG_DWORD.0,
            Some(&v as *const _ as *const c_void),
            4,
        );
    }
}

pub fn get_sz(sub: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut n = 0u32;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, sub, name, RRF_RT_REG_SZ, None, None, Some(&mut n))
            .ok()
            .ok()?;
        if n < 2 {
            return None;
        }
        let mut buf = vec![0u16; (n as usize + 1) / 2];
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub,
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

pub fn set_sz(sub: PCWSTR, name: PCWSTR, val: &str) {
    let wide: Vec<u16> = val.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            sub,
            name,
            REG_SZ.0,
            Some(wide.as_ptr() as *const c_void),
            (wide.len() * 2) as u32,
        );
    }
}

pub fn get_binary(sub: PCWSTR, name: PCWSTR, buf: &mut [u8]) -> bool {
    let mut n = buf.len() as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub,
            name,
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut n),
        )
        .is_ok()
            && n as usize == buf.len()
    }
}
