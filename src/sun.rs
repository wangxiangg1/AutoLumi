//! Local sunrise & sunset calculation using WinHTTP IP geolocation
//! (with automatic system-timezone fallback when offline) and the NOAA
//! solar position equations. Zero external crates required.

use std::ffi::c_void;

use windows::core::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};

pub struct SunTimes {
    /// Sunrise in local minutes since midnight (0..1440).
    pub sunrise: u16,
    /// Sunset in local minutes since midnight (0..1440).
    pub sunset: u16,
    /// Optional city name from IP geolocation.
    pub city: Option<String>,
    /// True if coordinates were estimated from system timezone (offline fallback).
    pub estimated: bool,
}

/// Fetches local coordinates via IP geolocation (falling back to timezone
/// estimation if offline) and computes today's sunrise & sunset.
pub fn detect_today() -> SunTimes {
    let st = unsafe { GetLocalTime() };
    let tz_offset_min = local_utc_offset_minutes();

    let (lat, lon, city, estimated) = fetch_ip_location()
        .map(|(la, lo, c)| (la, lo, c, false))
        .unwrap_or_else(|| {
            // Offline fallback: derive approximate longitude from UTC offset
            // (15 degrees per hour) and assume mid-latitude 35°N.
            let est_lon = (tz_offset_min as f64 / 4.0).clamp(-180.0, 180.0);
            (35.0, est_lon, None, true)
        });

    let (sunrise, sunset) = calc_sunrise_sunset(
        st.wYear as i32,
        st.wMonth as i32,
        st.wDay as i32,
        lat,
        lon,
        tz_offset_min,
    );

    SunTimes {
        sunrise,
        sunset,
        city,
        estimated,
    }
}

/// Returns local offset from UTC in minutes (e.g. UTC+8 -> +480).
fn local_utc_offset_minutes() -> i32 {
    unsafe {
        let mut tzi = TIME_ZONE_INFORMATION::default();
        let mode = GetTimeZoneInformation(&mut tzi);
        // Windows Bias satisfies: UTC = local + Bias, so local = UTC - Bias.
        let extra = match mode {
            1 => tzi.StandardBias,
            2 => tzi.DaylightBias,
            _ => 0,
        };
        -(tzi.Bias + extra)
    }
}

/// NOAA solar calculation for sunrise and sunset (accuracy ~1-2 minutes).
fn calc_sunrise_sunset(year: i32, month: i32, day: i32, lat_deg: f64, lon_deg: f64, tz_offset_min: i32) -> (u16, u16) {
    let doy = day_of_year(year, month, day) as f64;
    let pi = std::f64::consts::PI;
    let deg2rad = pi / 180.0;
    let rad2deg = 180.0 / pi;

    // Fractional year in radians (at noon).
    let gamma = (2.0 * pi / 365.0) * (doy - 1.0);

    // Equation of time (minutes).
    let eqtime = 229.18
        * (0.000075
            + 0.001868 * gamma.cos()
            - 0.032077 * gamma.sin()
            - 0.014615 * (2.0 * gamma).cos()
            - 0.040849 * (2.0 * gamma).sin());

    // Solar declination angle (radians).
    let decl = 0.006918
        - 0.399912 * gamma.cos()
        + 0.070257 * gamma.sin()
        - 0.006758 * (2.0 * gamma).cos()
        + 0.000907 * (2.0 * gamma).sin()
        - 0.002697 * (3.0 * gamma).cos()
        + 0.00148 * (3.0 * gamma).sin();

    let lat = lat_deg.clamp(-89.0, 89.0) * deg2rad;
    let zenith = 90.833 * deg2rad;
    let cos_ha = (zenith.cos() / (lat.cos() * decl.cos())) - lat.tan() * decl.tan();

    // Clamp for polar day/night edge cases.
    let ha_deg = cos_ha.clamp(-0.999, 0.999).acos() * rad2deg;

    let sunrise_utc = 720.0 - 4.0 * (lon_deg + ha_deg) - eqtime;
    let sunset_utc = 720.0 - 4.0 * (lon_deg - ha_deg) - eqtime;

    let to_local = |utc_min: f64| -> u16 {
        let m = (utc_min + tz_offset_min as f64).round() as i32;
        m.rem_euclid(1440) as u16
    };

    (to_local(sunrise_utc), to_local(sunset_utc))
}

fn day_of_year(year: i32, month: i32, day: i32) -> i32 {
    let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let m = (month.clamp(1, 12) - 1) as usize;
    cum[m] + day + if leap && month > 2 { 1 } else { 0 }
}

fn fetch_ip_location() -> Option<(f64, f64, Option<String>)> {
    // Try direct connection first (bypassing VPN/system proxy) so local city
    // detection reflects the user's real location; fall back to system proxy
    // only if direct access is unavailable.
    for use_proxy in [false, true] {
        // Primary: ip-api.com (fast, lightweight JSON).
        if let Some(body) = http_get(w!("ip-api.com"), w!("/json/?fields=status,lat,lon,city"), false, use_proxy) {
            if let (Some(lat), Some(lon)) = (json_f64(&body, "lat"), json_f64(&body, "lon")) {
                let city = json_str(&body, "city").filter(|s| !s.is_empty());
                return Some((lat, lon, city));
            }
        }
        // Fallback: geojs.io over HTTPS.
        if let Some(body) = http_get(w!("get.geojs.io"), w!("/v1/ip/geo.json"), true, use_proxy) {
            if let (Some(lat), Some(lon)) = (json_f64(&body, "latitude"), json_f64(&body, "longitude")) {
                let city = json_str(&body, "city").filter(|s| !s.is_empty());
                return Some((lat, lon, city));
            }
        }
    }
    None
}

fn http_get(host: PCWSTR, path: PCWSTR, https: bool, use_proxy: bool) -> Option<String> {
    unsafe {
        let access = if use_proxy {
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        };
        let session = WinHttpOpen(
            w!("AutoLumi/1.2"),
            access,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let _ = WinHttpSetTimeouts(session, 4000, 4000, 4000, 4000);

        let port = if https { 443 } else { 80 };
        let conn = WinHttpConnect(session, host, port, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let flags = if https { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let req = WinHttpOpenRequest(conn, w!("GET"), path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags);
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let mut out = Vec::new();
        let ok = WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();

        if ok {
            let mut buf = [0u8; 2048];
            loop {
                let mut avail = 0u32;
                if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                    break;
                }
                let to_read = (avail as usize).min(buf.len()) as u32;
                let mut read = 0u32;
                if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, to_read, &mut read).is_err() || read == 0 {
                    break;
                }
                out.extend_from_slice(&buf[..read as usize]);
                if out.len() > 16384 {
                    break;
                }
            }
        }

        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);

        if out.is_empty() {
            None
        } else {
            String::from_utf8(out).ok()
        }
    }
}

/// Minimal JSON number extractor for `"key": 39.9` or `"key": "39.9"`.
fn json_f64(json: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)?;
    let rest = &json[pos + pat.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    let val = val.strip_prefix('"').unwrap_or(val);
    let end = val
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(val.len());
    val[..end].parse::<f64>().ok()
}

/// Minimal JSON string extractor for `"key": "value"`.
fn json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)?;
    let rest = &json[pos + pat.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    let val = val.strip_prefix('"')?;
    let end = val.find('"')?;
    Some(val[..end].to_string())
}
