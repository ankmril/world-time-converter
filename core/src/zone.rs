//! Time zone maths for a place: its offset, wall-clock time and daylight saving at an instant, the instant for a
//! wall-clock time, its abbreviation, and its offset written out. A place is in an IANA zone (`Zone::Tz`) or at a
//! fixed offset in minutes (`Zone::Fixed`); offsets for IANA zones come from the browser (see host.rs).

use crate::{data, host, json, time};
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Zone { Tz(String), Fixed(i32) }

/// A place as the page sees it: `{name,tz,lat,lon}` or `{name,fixed,lat,lon}`, plus `local:true` for the viewer's own.
#[derive(Clone, Debug, PartialEq)]
pub struct Place { pub name: String, pub zone: Zone, pub lat: Option<f64>, pub lon: Option<f64>, pub local: bool }

impl Place {
    pub fn tz(name: &str, tz: &str, lat: Option<f64>, lon: Option<f64>) -> Place {
        Place { name: name.into(), zone: Zone::Tz(tz.into()), lat, lon, local: false }
    }
    pub fn json(&self, o: &mut String) {
        o.push_str("{\"name\":");
        json::str(o, &self.name);
        match &self.zone {
            Zone::Tz(tz) => { o.push_str(",\"tz\":"); json::str(o, tz) }
            Zone::Fixed(f) => { o.push_str(",\"fixed\":"); json::num(o, *f as f64) }
        }
        for (k, v) in [("lat", self.lat), ("lon", self.lon)] {
            o.push_str(",\""); o.push_str(k); o.push_str("\":");
            match v { Some(x) => json::num(o, x), None => o.push_str("null") }
        }
        if self.local { o.push_str(",\"local\":true"); }
        o.push('}');
    }
}

/// The zone id used in DATA and ABBR for a legacy or alias id.
pub fn canon(tz: &str) -> &str {
    data::CANON.iter().find(|(k, _)| *k == tz).map_or(tz, |(_, v)| v)
}

pub fn offset_min(z: &Zone, t: f64) -> i32 {
    match z { Zone::Fixed(f) => *f, Zone::Tz(tz) => host::offset_min(tz, t) }
}

/// The wall-clock time at a place: fields as in time::Utc, plus the offset and the local day number.
#[derive(Clone, Copy, Debug)]
pub struct Wall { pub y: f64, pub mo: f64, pub d: f64, pub h: f64, pub mi: f64, pub wd: f64, pub off: i32, pub day: f64 }

pub fn wall(z: &Zone, t: f64) -> Wall {
    let off = offset_min(z, t);
    let lt = t + off as f64 * 6e4;
    let u = time::utc(lt);
    Wall { y: u.y, mo: u.mo, d: u.d, h: u.h, mi: u.mi, wd: u.wd, off, day: (lt / time::DAY).floor() }
}

/// The instant when a place's clocks read a given date and time (months from 0; fields may overflow).
pub fn to_instant(z: &Zone, y: f64, mo: f64, d: f64, h: f64, mi: f64) -> f64 {
    let g = time::date_utc(y, mo, d, h, mi, 0.0);
    let o1 = offset_min(z, g);
    let mut t = g - o1 as f64 * 6e4;
    if let Zone::Tz(_) = z {
        let o2 = offset_min(z, t);
        if o2 != o1 { t = g - o2 as f64 * 6e4; }
    }
    t
}

thread_local! { static STD: RefCell<HashMap<(String, i64), i32>> = RefCell::new(HashMap::new()); }

/// A zone's standard offset in a year: the smaller of its offsets on 1 January and 1 July.
pub fn std_off(z: &Zone, y: f64) -> i32 {
    let tz = match z { Zone::Fixed(f) => return *f, Zone::Tz(tz) => tz };
    let key = (tz.clone(), y as i64);
    if let Some(v) = STD.with(|c| c.borrow().get(&key).copied()) { return v; }
    let v = offset_min(z, time::date_utc(y, 0.0, 1.0, 0.0, 0.0, 0.0)).min(offset_min(z, time::date_utc(y, 6.0, 1.0, 0.0, 0.0, 0.0)));
    STD.with(|c| c.borrow_mut().insert(key, v));
    v
}

pub fn is_dst(z: &Zone, t: f64) -> bool {
    match z {
        Zone::Fixed(_) => false,
        Zone::Tz(tz) => tz != "UTC" && offset_min(z, t) > std_off(z, time::utc(t).y),
    }
}

/// The abbreviation in use at an instant ("PST" or "PDT"), or "" if the zone has none in ABBR.
pub fn abbr_for(z: &Zone, t: f64) -> &'static str {
    let tz = match z { Zone::Tz(tz) if !tz.is_empty() => tz, _ => return "" };
    let Some((_, a)) = data::ABBR.iter().find(|(k, _)| *k == canon(tz)) else { return "" };
    let mut s = a.split(' ');
    let (std, dst) = (s.next().unwrap_or(""), s.next());
    match dst { Some(d) if is_dst(z, t) => d, _ => std }
}

fn hm(off: i32) -> String {
    let a = off.unsigned_abs();
    let mut s = (a / 60).to_string();
    if a % 60 != 0 { s += &format!(":{:02}", a % 60); }
    s
}
/// An offset as shown: "UTC+5:30", "UTC−8" (with a real minus sign).
pub fn fmt_off(off: i32) -> String { format!("UTC{}{}", if off < 0 { '\u{2212}' } else { '+' }, hm(off)) }
/// An offset as typed: "utc+5:30", "utc-8".
pub fn off_token(off: i32) -> String { format!("utc{}{}", if off < 0 { '-' } else { '+' }, hm(off)) }

pub fn fixed_place(off: i32) -> Place {
    Place { name: fmt_off(off), zone: Zone::Fixed(off), lat: Some(0.0), lon: Some(off as f64 / 4.0), local: false }
}

/// What makes two places the same zone: "f330" for a fixed offset, else the canonical zone id.
pub fn key_of(z: &Zone) -> String {
    match z { Zone::Fixed(f) => format!("f{f}"), Zone::Tz(tz) => canon(tz).to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_written_out() {
        assert_eq!(fmt_off(330), "UTC+5:30");
        assert_eq!(fmt_off(-480), "UTC\u{2212}8");
        assert_eq!(off_token(-210), "utc-3:30");
        assert_eq!(key_of(&Zone::Fixed(-60)), "f-60");
        assert_eq!(key_of(&Zone::Tz("Asia/Calcutta".into())), "Asia/Kolkata");
    }
    #[test]
    fn fixed_place_json() {
        let mut o = String::new();
        fixed_place(330).json(&mut o);
        assert_eq!(o, r#"{"name":"UTC+5:30","fixed":330,"lat":0,"lon":82.5}"#);
    }
}
