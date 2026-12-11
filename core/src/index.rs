//! The name index: every way of naming a place (names, aliases, abbreviations, zone ids, and the cities in the
//! browser's zone ids), built once from DATA and the browser's zone list. Also the places by name, the viewer's own
//! zone (LOCAL) and UTC.

use crate::data::{DATA, SKIP};
use crate::parse::norm;
use crate::zone::{canon, Place, Zone};
use crate::host;
use std::collections::{HashMap, HashSet};

/// What a name in the index points to: a place, and the kind of name ("s", "d" or "a" for an abbreviation of
/// standard, daylight or any time; "" for a plain name).
pub struct Entry { pub place: usize, pub kind: String }

pub struct Index {
    pub places: Vec<Place>,
    /// Places by name, in the order first seen (a later line with the same name replaces the place)
    pub by_name: Vec<(String, usize)>,
    entries: HashMap<String, Entry>,
    /// Every name in the index, longest first, so "new york" is taken before "york"
    pub keys: Vec<String>,
    pub local: Place,
    pub utc: Place,
}

/// Length as JavaScript counts it (UTF-16 units), which decides the order of equally long names.
pub fn js_len(s: &str) -> usize { s.encode_utf16().count() }

/// A number as JavaScript's Number() reads one ("" is 0, junk is NaN).
fn number(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { 0.0 } else { s.parse().unwrap_or(f64::NAN) }
}

const SKIP_PREFIX: [&str; 8] = ["Etc/", "Antarctica/", "SystemV/", "US/", "Canada/", "Mexico/", "Brazil/", "Chile/"];

impl Index {
    pub fn get(&self, key: &str) -> Option<&Entry> { self.entries.get(key) }
    pub fn place(&self, i: usize) -> &Place { &self.places[i] }

    fn add(&mut self, order: &mut Vec<String>, alias: &str, place: usize, kind: &str) {
        let k = norm(alias);
        if !k.is_empty() && !self.entries.contains_key(&k) {
            order.push(k.clone());
            self.entries.insert(k, Entry { place, kind: kind.into() });
        }
    }

    /// `zones` is the browser's zone ids, one per line; `dev_tz` the viewer's own zone.
    pub fn build(zones: &str, dev_tz: &str) -> Index {
        let utc0 = Place::tz("UTC", "UTC", Some(51.48), Some(0.0));
        let mut ix = Index { places: vec![], by_name: vec![], entries: HashMap::new(), keys: vec![], local: utc0.clone(), utc: utc0 };
        let mut order = Vec::new();
        let mut tz_first: HashMap<String, usize> = HashMap::new();
        // a zone on the browser's list is known to work; only others are asked about (building a formatter is slow)
        let listed: HashSet<&str> = zones.split('\n').map(canon).collect();
        let known = |tz: &str| listed.contains(canon(tz)) || host::zone_ok(tz);

        for line in DATA.split('\n') {
            let f: Vec<&str> = line.split(';').collect();
            let field = |i: usize| f.get(i).copied().unwrap_or("");
            let (name, tz, al) = (field(0), field(1), field(4));
            if !known(tz) { continue; }
            let p = ix.places.len();
            ix.places.push(Place::tz(name, tz, Some(number(field(2))), Some(number(field(3)))));
            match ix.by_name.iter_mut().find(|(n, _)| n == name) { Some(e) => e.1 = p, None => ix.by_name.push((name.into(), p)) }
            tz_first.entry(canon(tz).to_string()).or_insert(p);
            for a in al.split(',').filter(|a| !a.is_empty()) {
                let mut it = a.split(':');
                let (w, kind) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
                ix.add(&mut order, w, p, kind);
            }
            ix.add(&mut order, name, p, "");
        }

        for tz in zones.split('\n') {
            if !tz.contains('/') || SKIP_PREFIX.iter().any(|x| tz.starts_with(x)) { continue; }
            let city = tz.rsplit('/').next().unwrap_or("").replace('_', " ");
            let k = norm(&city);
            let p = match tz_first.get(canon(tz)) {
                Some(&r) if norm(&ix.places[r].name) == k => r,
                _ => { ix.places.push(Place::tz(&city, tz, None, None)); ix.places.len() - 1 }
            };
            ix.add(&mut order, tz, p, "");
            if js_len(&k) > 2 && !SKIP.contains(&k.as_str()) { ix.add(&mut order, &k, p, ""); }
        }

        order.sort_by(|a, b| js_len(b).cmp(&js_len(a))); // stable, like JS sort
        ix.keys = order;

        let dev = if !dev_tz.is_empty() && known(dev_tz) { dev_tz } else { "UTC" };
        let rep = tz_first.get(canon(dev)).map(|&r| &ix.places[r]);
        ix.local = Place { name: "Your time".into(), zone: Zone::Tz(dev.into()), lat: rep.and_then(|p| p.lat), lon: rep.and_then(|p| p.lon), local: true };
        if let Some((_, i)) = ix.by_name.iter().find(|(n, _)| n == "UTC") { ix.utc = ix.places[*i].clone(); }
        ix
    }
}
