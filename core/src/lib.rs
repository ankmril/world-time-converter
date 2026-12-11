//! The World Time Converter's core, compiled to WebAssembly (js/core.wasm) for the website and the Android app:
//! the place data, time zone maths, the query parser, and the time and date wording. The page keeps only what
//! touches the screen (js/chart.js, js/app.js); js/core.js is the bridge, and is the only file that calls this.
//!
//! The boundary is plain numbers and UTF-8 text. Text goes in as (pointer, length) in memory from `wt_alloc`; a
//! function that returns text returns its length, and the text is at `wt_out()` until the next call. Places go in
//! as a zone: a fixed offset in minutes, or NaN and an IANA zone id. Structured results come back as JSON.

mod data;
mod host;
mod index;
mod json;
mod parse;
mod text;
mod time;
mod zone;

use index::Index;
use std::cell::RefCell;
use std::sync::OnceLock;
use zone::Zone;

static INDEX: OnceLock<Index> = OnceLock::new();
thread_local! {
    static OUT: RefCell<String> = RefCell::new(String::new());
    static NUMS: RefCell<[f64; 8]> = const { RefCell::new([0.0; 8]) };
}

fn ix() -> &'static Index { INDEX.get_or_init(|| Index::build("", "UTC")) }

/// Keeps a text result for the page to read, and returns its length.
fn out(s: String) -> usize {
    OUT.with(|o| { let n = s.len(); *o.borrow_mut() = s; n })
}

/// The text the page passed in at (p, n).
unsafe fn text_in<'a>(p: *const u8, n: usize) -> &'a str {
    if n == 0 { return ""; }
    std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("")
}

unsafe fn zone_in(fixed: f64, tp: *const u8, tn: usize) -> Zone {
    if fixed.is_nan() { Zone::Tz(text_in(tp, tn).to_string()) } else { Zone::Fixed(fixed as i32) }
}

/* ---------- memory ---------- */

#[no_mangle]
pub extern "C" fn wt_alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
#[no_mangle]
pub unsafe extern "C" fn wt_free(p: *mut u8, n: usize) {
    if n > 0 { drop(Vec::from_raw_parts(p, 0, n)); }
}
#[no_mangle]
pub extern "C" fn wt_out() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }
#[no_mangle]
pub extern "C" fn wt_nums() -> *const f64 { NUMS.with(|n| n.borrow().as_ptr()) }

/* ---------- setup ---------- */

/// Builds the name index from the browser's zone ids (one per line) and the viewer's zone, and returns the tables
/// the page needs as JSON: {MON, WD, WDL, DEFAULTS, byName: [places], local: place}.
#[no_mangle]
pub unsafe extern "C" fn wt_init(zp: *const u8, zn: usize, dp: *const u8, dn: usize) -> usize {
    let ix = INDEX.get_or_init(|| Index::build(text_in(zp, zn), text_in(dp, dn)));
    let mut o = String::from("{\"MON\":");
    json::strs(&mut o, &data::MON);
    o += ",\"WD\":"; json::strs(&mut o, &data::WD);
    o += ",\"WDL\":"; json::strs(&mut o, &data::WDL);
    o += ",\"DEFAULTS\":"; json::strs(&mut o, &data::DEFAULTS);
    o += ",\"byName\":[";
    for (i, (_, p)) in ix.by_name.iter().enumerate() {
        if i > 0 { o.push(','); }
        ix.place(*p).json(&mut o);
    }
    o += "],\"local\":"; ix.local.json(&mut o);
    o.push('}');
    out(o)
}

/* ---------- reading queries ---------- */

#[no_mangle]
pub unsafe extern "C" fn wt_parse(p: *const u8, n: usize, now: f64) -> usize { out(parse::parse(ix(), text_in(p, n), now).json()) }
#[no_mangle]
pub unsafe extern "C" fn wt_set_mer(p: *const u8, n: usize, mp: *const u8, mn: usize) -> usize { out(parse::set_mer(text_in(p, n), text_in(mp, mn))) }
#[no_mangle]
pub unsafe extern "C" fn wt_resolve(p: *const u8, n: usize) -> usize {
    out(match parse::resolve_place(ix(), text_in(p, n)) { Some(pl) => { let mut o = String::new(); pl.json(&mut o); o } None => "null".into() })
}

/* ---------- time zone maths ---------- */

/// Writes y, mo, d, h, mi, wd, off, day to `wt_nums()`.
#[no_mangle]
pub unsafe extern "C" fn wt_wall(fixed: f64, tp: *const u8, tn: usize, t: f64) {
    let w = zone::wall(&zone_in(fixed, tp, tn), t);
    NUMS.with(|n| *n.borrow_mut() = [w.y, w.mo, w.d, w.h, w.mi, w.wd, w.off as f64, w.day]);
}
#[no_mangle]
pub unsafe extern "C" fn wt_to_instant(fixed: f64, tp: *const u8, tn: usize, y: f64, mo: f64, d: f64, h: f64, mi: f64) -> f64 {
    zone::to_instant(&zone_in(fixed, tp, tn), y, mo, d, h, mi)
}
#[no_mangle]
pub unsafe extern "C" fn wt_std_off(fixed: f64, tp: *const u8, tn: usize, y: f64) -> i32 { zone::std_off(&zone_in(fixed, tp, tn), y) }
#[no_mangle]
pub unsafe extern "C" fn wt_is_dst(fixed: f64, tp: *const u8, tn: usize, t: f64) -> i32 { zone::is_dst(&zone_in(fixed, tp, tn), t) as i32 }
#[no_mangle]
pub unsafe extern "C" fn wt_abbr(fixed: f64, tp: *const u8, tn: usize, t: f64) -> usize { out(zone::abbr_for(&zone_in(fixed, tp, tn), t).into()) }
#[no_mangle]
pub unsafe extern "C" fn wt_key(fixed: f64, tp: *const u8, tn: usize) -> usize { out(zone::key_of(&zone_in(fixed, tp, tn))) }
#[no_mangle]
pub unsafe extern "C" fn wt_canon(tp: *const u8, tn: usize) -> usize { out(zone::canon(text_in(tp, tn)).into()) }
#[no_mangle]
pub extern "C" fn wt_fmt_off(off: i32) -> usize { out(zone::fmt_off(off)) }
#[no_mangle]
pub extern "C" fn wt_off_token(off: i32) -> usize { out(zone::off_token(off)) }
#[no_mangle]
pub extern "C" fn wt_fixed_place(off: i32) -> usize { let mut o = String::new(); zone::fixed_place(off).json(&mut o); out(o) }

/* ---------- clock and date strings ---------- */

#[no_mangle]
pub extern "C" fn wt_pad(n: f64) -> usize { out(text::pad(n)) }
/// The digits and the am/pm marker, separated by U+0001.
#[no_mangle]
pub extern "C" fn wt_time_parts(h: f64, mi: f64, h24: i32) -> usize { let (t, m) = text::time_parts(h, mi, h24 != 0); out(t + "\u{1}" + m) }
#[no_mangle]
pub extern "C" fn wt_time_str(h: f64, mi: f64, h24: i32) -> usize { out(text::time_str(h, mi, h24 != 0)) }
#[no_mangle]
pub extern "C" fn wt_date_str(y: f64, mo: f64, d: f64, wd: f64, this_year: f64) -> usize { out(text::date_str(y, mo, d, wd, this_year)) }
#[no_mangle]
pub extern "C" fn wt_dur_str(ms: f64) -> usize { out(text::dur_str(ms)) }
