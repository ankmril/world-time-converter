//! What the core asks the page for: the things only the browser knows. In WebAssembly these are imports that
//! js/core.js supplies. Time zone offsets come from the browser's Intl, so its time zone data stays in charge and
//! the core carries none. Built natively for `cargo test`, they're simple stand-ins (every zone is UTC).

#[cfg(target_arch = "wasm32")]
mod imp {
    #[link(wasm_import_module = "host")]
    extern "C" {
        fn offset(tz: *const u8, n: usize, t: f64) -> i32;
        fn tz_ok(tz: *const u8, n: usize) -> i32;
        fn fold(s: *const u8, n: usize, out: *mut u8, cap: usize) -> i32;
    }
    pub fn offset_min(tz: &str, t: f64) -> i32 { unsafe { offset(tz.as_ptr(), tz.len(), t) } }
    pub fn zone_ok(tz: &str) -> bool { unsafe { tz_ok(tz.as_ptr(), tz.len()) != 0 } }
    pub fn fold_text(s: &str) -> String {
        let mut cap = s.len() * 3 + 16;
        loop {
            let mut buf = vec![0u8; cap];
            let n = unsafe { fold(s.as_ptr(), s.len(), buf.as_mut_ptr(), cap) };
            if n >= 0 {
                buf.truncate(n as usize);
                return String::from_utf8(buf).unwrap_or_default();
            }
            cap = (-n) as usize; // too small: the page said how much it needs
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn offset_min(_tz: &str, _t: f64) -> i32 { 0 }
    pub fn zone_ok(tz: &str) -> bool { !tz.is_empty() && !tz.contains(' ') }
    pub fn fold_text(s: &str) -> String { s.to_lowercase() }
}

/// Minutes ahead of UTC in an IANA zone at an instant (`Intl.DateTimeFormat`). 0 for an invalid instant.
pub fn offset_min(tz: &str, t: f64) -> i32 {
    if t.is_finite() && t.abs() <= 8.64e15 { imp::offset_min(tz, t) } else { 0 }
}
/// Whether the browser knows a zone id.
pub fn zone_ok(tz: &str) -> bool { imp::zone_ok(tz) }
/// Lower case with accents dropped: `toLowerCase()`, then NFD with the combining marks U+0300–U+036F removed.
/// Plain ASCII needs only lower-casing, so it doesn't go to the page.
pub fn fold(s: &str) -> String { if s.is_ascii() { s.to_ascii_lowercase() } else { imp::fold_text(s) } }
