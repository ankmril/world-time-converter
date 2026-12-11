//! Reading what people type. `parse` normalises the text, takes out the places and zones it names, then the date,
//! am or pm and the time, and resolves them to an instant. It follows the JavaScript it replaced step for step, so
//! the same text reads the same way. Where those regexes used a lookahead, which this regex engine doesn't have, the
//! match is checked by hand afterwards and the search resumes one character on, as JavaScript would.

use crate::index::{js_len, Index};
use crate::time::{date_utc, js_num, utc};
use crate::zone::{fixed_place, off_token, to_instant, wall, Place, Wall};
use crate::json;
use regex_lite::{Captures, Regex};
use std::sync::OnceLock;

/* ---------- patterns ---------- */

/// JavaScript's \s: the characters `norm` and `set_mer` treat as space before the text is tidied.
const WS: &str = r"[\t\n\x{0B}\x{0C}\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";
fn js_ws(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
const MONS: &str = "january|jan|february|febuary|feb|march|mar|april|apr|may|june|jun|july|jul|august|aug|september|sept|sep|october|oct|november|nov|december|dec";
const DUR: &str = r"((?:\d+(?:\.\d+)?\s*(?:hours|hour|hrs|hr|h|minutes|minute|mins|min|m)\b\s*(?:and\s+)?)+)";
const NUMS: &str = "one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fourty|fifty";

struct Res {
    ampm: Regex, oclock: Regex, arrow: Regex,
    z_utc: Regex, z_off: Regex, z_z: Regex,
    w_half: Regex, w_hour: Regex, w_quarter: Regex, w_tens: Regex, w_num: Regex,
    d_iso: Regex, d_dm: Regex, d_md: Regex, d_md_not: Regex, d_md_year: Regex, d_dat: Regex, d_tmr: Regex, d_yday: Regex,
    d_today: Regex, d_in: Regex, d_later: Regex, d_ago: Regex, d_wday: Regex,
    hm: Regex, hm_not: Regex,
    m_dig: Regex, m_ampm: Regex, m_morn: Regex, m_aft: Regex, m_night: Regex,
    t_noon: Regex, t_midnight: Regex, t_rel: Regex, t_half: Regex, t_hm: Regex, t_hhmm: Regex, t_h: Regex, t_n: Regex,
    p_epoch: Regex, p_iso: Regex, r_nowpm: Regex, r_in: Regex, r_later: Regex, r_ago: Regex, dur_part: Regex, now: Regex,
    sm_ampm: Regex, sm_word: Regex,
}

fn res() -> &'static Res {
    static R: OnceLock<Res> = OnceLock::new();
    R.get_or_init(|| {
        let re = |p: &str| Regex::new(p).expect("pattern");
        Res {
            ampm: re(&format!(r"(^|[^a-z])([ap])\.{WS}?m(\.?)")),
            oclock: re(&format!(r"\bo{WS}?clock\b")),
            arrow: re(r"→|=>|->"),
            z_utc: re(r"\b(?:utc|gmt)\s*([+-])\s*(\d{1,2})(?:[:.]?(\d{2}))?\b"),
            z_off: re(r"(^|\s)([+-])(\d{2}):?(\d{2})\b"),
            z_z: re(r"(\d)z\b"),
            w_half: re(r"\b(?:half an hour|a half hour|half hour)\b"),
            w_hour: re(r"\ban? hour\b"),
            w_quarter: re(r"\ba quarter\b"),
            w_tens: re(r"\b(twenty|thirty|forty|fourty|fifty)[\s-]+(one|two|three|four|five|six|seven|eight|nine)\b"),
            w_num: re(&format!(r"\b({NUMS})\b")),
            d_iso: re(r"\b(\d{4})-(\d{1,2})-(\d{1,2})"),
            d_dm: re(&format!(r"\b(\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?({MONS})\b(?:\s+(\d{{4}})\b)?")),
            d_md: re(&format!(r"\b({MONS})\s+(\d{{1,2}})(?:st|nd|rd|th)?\b")),
            d_md_not: re(r"^\s*(?:[:.h]\d|am\b|pm\b|a\b|p\b|h\b|mins?\b|minutes?\b|hours?\b|hrs?\b|to\b|past\b|after\b|before\b|till?\b|until\b)"),
            d_md_year: re(r"^\s+(\d{4})\b"),
            d_dat: re(r"\bday after (?:tomorrow|tmrw|tmr)\b"),
            d_tmr: re(r"\b(?:tomorrow|tomorow|tommorow|tommorrow|tmrw|tmrow|tmr)\b"),
            d_yday: re(r"\byesterday\b"),
            d_today: re(r"\b(today|tonight|tonite)\b"),
            d_in: re(r"\bin\s+(\d+)\s*(?:d|days?)\b"),
            d_later: re(r"\b(\d+)\s*(?:d|days?)\s+(?:from now|later)\b"),
            d_ago: re(r"\b(\d+)\s*(?:d|days?)\s+ago\b"),
            d_wday: re(r"\b(?:(next|this|coming)\s+)?(monday|mon|tuesday|tues|tue|wednesday|weds|wed|thursday|thurs|thur|thu|friday|fri|saturday|sat|sunday|sun)\b"),
            hm: re(r"\b(\d{1,2}) ([1-5]\d)\b"),
            hm_not: re(r"^ ?(?:minutes?|mins?|m|hours?|hrs?|h|to|past|after|before|till?|until|of|days?)\b"),
            m_dig: re(r"(\d)\s*(am|pm|a|p)"),
            m_ampm: re(r"\b(am|pm)\b"),
            m_morn: re(r"\b(?:in the |this )?morning\b"),
            m_aft: re(r"\b(?:in the |this )?(?:afternoon|evening)\b"),
            m_night: re(r"\b(?:at |in the )?night\b"),
            t_noon: re(r"\b(?:12\s*)?(?:noon|midday|mid-?\s?day)\b"),
            t_midnight: re(r"\b(?:12\s*)?midnight\b"),
            t_rel: re(r"\b(?:(\d{1,2})\s*(minutes|minute|mins|min|m)?|(quarter|half))\s+(to|till|til|until|before|of|past|after)\s+(\d{1,2})(?:[:.](\d{2}))?\b"),
            t_half: re(r"\bhalf\s+(\d{1,2})\b"),
            t_hm: re(r"\b(\d{1,2})[:.h](\d{2})(?::\d{2})?\b"),
            t_hhmm: re(r"\b(\d{3,4})\b"),
            t_h: re(r"\b(\d{1,2})h\b"),
            t_n: re(r"\b(\d{1,2})\b"),
            p_epoch: re(r"^\d{10}(\d{3})?$"),
            p_iso: re(r"^(\d{4})-(\d{2})-(\d{2})[t ](\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?\s*(z|[+-]\d{2}:?\d{2})$"),
            r_nowpm: re(&format!(r"\bnow\s*([+-])\s*{DUR}")),
            r_in: re(&format!(r"\bin\s+{DUR}")),
            r_later: re(&format!(r"{DUR}\s*(?:from now|later)\b")),
            r_ago: re(&format!(r"{DUR}\s*ago\b")),
            dur_part: re(r"(\d+(?:\.\d+)?)\s*(hours|hour|hrs|hr|h|minutes|minute|mins|min|m)\b"),
            now: re(r"\bnow\b"),
            sm_ampm: re(&format!(r"(?i)(\d){WS}*([ap])")),
            sm_word: re(&format!(r"(?i){WS}+(?:am|pm)")),
        }
    })
}

/* ---------- small helpers ---------- */

fn g<'a>(c: &Captures<'a>, i: usize) -> Option<&'a str> { c.get(i).map(|m| m.as_str()) }
fn gs<'a>(c: &Captures<'a>, i: usize) -> &'a str { g(c, i).unwrap_or("") }
/// A captured number, as JavaScript's unary + reads it.
fn n(c: &Captures, i: usize) -> f64 { gs(c, i).parse().unwrap_or(f64::NAN) }
fn first_char_len(s: &str) -> usize { s.chars().next().map_or(1, |c| c.len_utf8()) }
fn az(c: Option<char>) -> bool { c.is_some_and(|c| c.is_ascii_lowercase()) }
fn alnum(b: Option<&u8>) -> bool { b.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) }

/// JavaScript's `replace` for a pattern that ended in a lookahead. `ok` gets each match and the text after it, and
/// returns where the match really ends, or None if the lookahead fails; then the search resumes a character on.
fn replace_where(re: &Regex, s: &str, global: bool, mut ok: impl FnMut(&Captures, &str) -> Option<usize>,
                 mut with: impl FnMut(&Captures, usize) -> String) -> String {
    let (mut out, mut last, mut at) = (String::new(), 0, 0);
    while at <= s.len() {
        let Some(c) = re.captures_at(s, at) else { break };
        let m = c.get(0).unwrap();
        match ok(&c, &s[m.end()..]) {
            Some(end) => {
                out.push_str(&s[last..m.start()]);
                out.push_str(&with(&c, end));
                last = end;
                at = if end > m.start() { end } else { m.start() + first_char_len(&s[m.start()..]) };
                if !global { break; }
            }
            None => at = m.start() + first_char_len(&s[m.start()..]),
        }
    }
    out.push_str(&s[last..]);
    out
}

/// The words left over once everything understood is taken out, less filler words.
fn leftovers(s: &str) -> Vec<String> {
    const FILL: &str = "at in on the to from for is it its what whats when time times zone timezone local standard daylight summer please pls convert conversion show me and a an of by around about approx approximately exactly sharp right this next coming vs versus equals eq will be would hrs hr h st o clock";
    s.split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|w| !w.is_empty() && !FILL.split(' ').any(|f| f == *w))
        .map(String::from).collect()
}

/* ---------- normalising ---------- */

/// Lower case, accents dropped, "a.m." made "am", quotes and punctuation removed, arrows read as "to", single spaces.
pub fn norm(raw: &str) -> String {
    // most names are plain words: nothing below would change them but the case
    let plain = raw.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'/' | b'_' | b'-' | b'+' | b':'));
    if plain && !raw.starts_with(' ') && !raw.ends_with(' ') && !raw.contains("  ") && !raw.to_ascii_lowercase().contains("clock") {
        return raw.to_ascii_lowercase();
    }
    let r = res();
    let s: String = crate::host::fold(raw).chars().map(|c| if matches!(c, '\u{2212}' | '\u{2013}' | '\u{2014}') { '-' } else { c }).collect();
    // each pattern below needs a certain character or word, and most text has none: skip the regex then
    // a.m. → am, but not where a letter follows; the final dot may be left behind for that
    let s = if !s.contains('.') { s } else { replace_where(&r.ampm, &s, true,
        |c, rest| {
            let end = c.get(0).unwrap().end();
            if !az(rest.chars().next()) { Some(end) } else if gs(c, 3) == "." { Some(end - 1) } else { None }
        },
        |c, _| format!("{}{}m", gs(c, 1), gs(c, 2))) };
    let s: String = s.chars().filter(|c| !matches!(c, '\u{2018}' | '\u{2019}' | '\'')).collect();
    let s = if s.contains("clock") { r.oclock.replace_all(&s, " ").into_owned() } else { s };
    let s = if s.contains('→') || s.contains("=>") || s.contains("->") { r.arrow.replace_all(&s, " to ").into_owned() } else { s };
    let cs: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    for (i, &c) in cs.iter().enumerate() {
        let gone = (c == '.' && !cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
            || matches!(c, ',' | ';' | '!' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\u{201c}' | '\u{201d}' | '@' | '|');
        o.push(if gone { ' ' } else { c });
    }
    o.split(js_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/* ---------- places and zones ---------- */

pub struct Hit { pub pos: usize, pub place: Place, pub typed: String, pub kind: String }

/// Takes out every place and zone named, in the order they appear, and returns them with the text that's left.
pub fn extract_zones(ix: &Index, s: &str) -> (Vec<Hit>, String) {
    let r = res();
    let mut hits = Vec::new();
    let spaces = |n: usize| " ".repeat(n);
    let s = r.z_utc.replace_all(s, |c: &Captures| {
        let m = c.get(0).unwrap();
        let off = (if gs(c, 1) == "-" { -1.0 } else { 1.0 }) * (n(c, 2) * 60.0 + g(c, 3).map_or(0.0, |x| x.parse().unwrap_or(0.0)));
        if off.abs() <= 840.0 { let o = off as i32; hits.push(Hit { pos: m.start(), place: fixed_place(o), typed: off_token(o), kind: "a".into() }); }
        spaces(m.len())
    }).into_owned();
    let s = r.z_off.replace_all(&s, |c: &Captures| {
        let m = c.get(0).unwrap();
        let off = (if gs(c, 2) == "-" { -1.0 } else { 1.0 }) * (n(c, 3) * 60.0 + n(c, 4));
        if off.abs() > 840.0 { return m.as_str().to_string(); }
        let o = off as i32;
        hits.push(Hit { pos: m.start(), place: fixed_place(o), typed: off_token(o), kind: "a".into() });
        gs(c, 1).to_string() + &spaces(m.len() - gs(c, 1).len())
    }).into_owned();
    let s = r.z_z.replace_all(&s, |c: &Captures| {
        hits.push(Hit { pos: c.get(0).unwrap().start(), place: ix.utc.clone(), typed: "utc".into(), kind: "a".into() });
        gs(c, 1).to_string() + " "
    }).into_owned();
    let mut pd = format!(" {s} ");
    // a name can only be in the text if its first two characters are: a quick test that skips most of the index
    let (mut pairs, mut singles) = ([0u64; 1024], [0u64; 4]);
    for w in pd.as_bytes().windows(2) { let x = (w[0] as usize) << 8 | w[1] as usize; pairs[x >> 6] |= 1 << (x & 63); }
    for &c in pd.as_bytes() { singles[c as usize >> 6] |= 1 << (c & 63); }
    let maybe = |k: &[u8]| match k {
        [a, b, ..] => { let x = (*a as usize) << 8 | *b as usize; pairs[x >> 6] >> (x & 63) & 1 == 1 }
        [a] => singles[*a as usize >> 6] >> (a & 63) & 1 == 1,
        [] => false,
    };
    for k in ix.keys.iter().filter(|k| maybe(k.as_bytes())) {
        let mut from = 0;
        while let Some(f) = pd[from..].find(k.as_str()) {
            let i = from + f;
            let (b, a) = (pd.as_bytes().get(i - 1), pd.as_bytes().get(i + k.len()));
            if (!alnum(b) || (b.is_some_and(|b| b.is_ascii_digit()) && js_len(k) > 2)) && !alnum(a) {
                let e = ix.get(k).unwrap();
                hits.push(Hit { pos: i - 1, place: ix.place(e.place).clone(), typed: k.clone(), kind: e.kind.clone() });
                pd.replace_range(i..i + k.len(), &spaces(k.len()));
            }
            from = i + first_char_len(&pd[i..]);
        }
    }
    hits.sort_by_key(|h| h.pos); // stable, like JS sort
    (hits, pd[1..pd.len() - 1].to_string())
}

/* ---------- words, dates, am/pm and times ---------- */

fn num_word(w: &str) -> f64 {
    let i = NUMS.split('|').position(|x| x == w).unwrap_or(0);
    [1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 20., 30., 40., 40., 50.][i]
}
/// Number words as digits, and "half an hour", "an hour" and "a quarter" in the forms the patterns expect.
fn words(s: &str) -> String {
    let r = res();
    let s = r.w_half.replace_all(s, "30 min");
    let s = r.w_hour.replace_all(&s, "1 hour");
    let s = r.w_quarter.replace_all(&s, "quarter");
    let s = r.w_tens.replace_all(&s, |c: &Captures| js_num(num_word(gs(c, 1)) + num_word(gs(c, 2))));
    r.w_num.replace_all(&s, |c: &Captures| js_num(num_word(gs(c, 1)))).into_owned()
}

struct DateFound { date: Option<[f64; 3]>, mer: Option<&'static str>, rest: String }

fn extract_date(s: &str, today: &Wall) -> DateFound {
    let r = res();
    let mut date: Option<[f64; 3]> = None;
    let mut mer = None;
    fn set(date: &mut Option<[f64; 3]>, y: f64, mo: f64, d: f64) {
        if date.is_some() { return; }
        let u = utc(date_utc(y, mo, d, 0.0, 0.0, 0.0));
        *date = Some([u.y, u.mo, u.d]);
    }
    let rel = |date: &mut Option<[f64; 3]>, k: f64| set(date, today.y, today.mo, today.d + k);
    let md = |date: &mut Option<[f64; 3]>, d: f64, mon: &str, y: Option<&str>| {
        let mo = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].iter().position(|m| mon.starts_with(m)).unwrap_or(0) as f64;
        let mut yr = y.map_or(today.y, |y| y.parse().unwrap_or(f64::NAN));
        if d < 1.0 || d > utc(date_utc(yr, mo + 1.0, 0.0, 0.0, 0.0, 0.0)).d { return; }
        if y.is_none() && date_utc(yr, mo, d, 0.0, 0.0, 0.0) < date_utc(today.y, today.mo, today.d - 31.0, 0.0, 0.0, 0.0) { yr += 1.0; }
        set(date, yr, mo, d);
    };
    // 2026-12-11, with a "t" eaten if a time follows straight on
    let s = replace_where(&r.d_iso, s, false, |c, rest| {
        let e = c.get(0).unwrap().end();
        let b = rest.as_bytes();
        Some(if b.first() == Some(&b't') && b.get(1).is_some_and(|d| d.is_ascii_digit()) { e + 1 } else { e })
    }, |c, _| { let (mo, d) = (n(c, 2), n(c, 3)); if (1.0..=12.0).contains(&mo) && (1.0..=31.0).contains(&d) { set(&mut date, n(c, 1), mo - 1.0, d) } " ".into() });
    let s = r.d_dm.replace(&s, |c: &Captures| { md(&mut date, n(c, 1), gs(c, 2), g(c, 3)); " " }).into_owned();
    // "dec 11", unless what follows makes the number a time ("dec 5 to 6", "jan 1 2pm" is fine)
    let s = replace_where(&r.d_md, &s, false, |c, rest| {
        if r.d_md_not.is_match(rest) { return None; }
        let e = c.get(0).unwrap().end();
        Some(r.d_md_year.find(rest).map_or(e, |y| e + y.end()))
    }, |c, end| {
        let m = c.get(0).unwrap();
        let tail = &s[m.end()..end];
        let y = r.d_md_year.captures(tail).and_then(|y| y.get(1)).map(|y| y.as_str().to_string());
        md(&mut date, n(c, 2), gs(c, 1), y.as_deref());
        " ".into()
    });
    let s = r.d_dat.replace(&s, |_: &Captures| { rel(&mut date, 2.0); " " }).into_owned();
    let s = r.d_tmr.replace(&s, |_: &Captures| { rel(&mut date, 1.0); " " }).into_owned();
    let s = r.d_yday.replace(&s, |_: &Captures| { rel(&mut date, -1.0); " " }).into_owned();
    let s = r.d_today.replace(&s, |c: &Captures| { rel(&mut date, 0.0); if gs(c, 1) != "today" { mer = Some("pm"); } " " }).into_owned();
    let s = r.d_in.replace(&s, |c: &Captures| { rel(&mut date, n(c, 1)); " " }).into_owned();
    let s = r.d_later.replace(&s, |c: &Captures| { rel(&mut date, n(c, 1)); " " }).into_owned();
    let s = r.d_ago.replace(&s, |c: &Captures| { rel(&mut date, -n(c, 1)); " " }).into_owned();
    let s = r.d_wday.replace(&s, |c: &Captures| {
        let w = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"].iter().position(|d| gs(c, 2).starts_with(d)).unwrap_or(0) as f64;
        let mut delta = (w - today.wd + 7.0) % 7.0;
        if gs(c, 1) == "next" && delta == 0.0 { delta = 7.0; }
        rel(&mut date, delta);
        " "
    }).into_owned();
    DateFound { date, mer, rest: s }
}

struct MerFound { mer: Option<&'static str>, night: bool, rest: String }

fn extract_mer(s: &str) -> MerFound {
    let r = res();
    let (mut mer, mut night) = (None, false);
    let s = replace_where(&r.m_dig, s, true, |c, rest| (!az(rest.chars().next())).then(|| c.get(0).unwrap().end()),
        |c, _| { mer = Some(if gs(c, 2).starts_with('a') { "am" } else { "pm" }); gs(c, 1).to_string() + " " });
    let s = r.m_ampm.replace_all(&s, |c: &Captures| { if mer.is_none() { mer = Some(if gs(c, 1) == "am" { "am" } else { "pm" }); } " " }).into_owned();
    let s = r.m_morn.replace_all(&s, |_: &Captures| { mer = mer.or(Some("am")); " " }).into_owned();
    let s = r.m_aft.replace_all(&s, |_: &Captures| { mer = mer.or(Some("pm")); " " }).into_owned();
    let s = r.m_night.replace_all(&s, |_: &Captures| { night = true; " " }).into_owned();
    MerFound { mer, night, rest: s }
}

struct TimeFound { h: f64, mi: f64, delta: f64, h24: bool, rest: String }

fn is24(txt: &str, h: f64) -> bool { h > 12.0 || h == 0.0 || (txt.len() == 2 && txt.starts_with('0')) }

/// The first match of a pattern that `f` accepts, with the matched text taken out of `s`.
fn first_valid(re: &Regex, s: &str, f: impl Fn(&Captures) -> Option<(f64, f64, f64, bool)>) -> Option<TimeFound> {
    re.captures_iter(s).find_map(|c| {
        let m = c.get(0).unwrap();
        f(&c).map(|(h, mi, delta, h24)| TimeFound { h, mi, delta, h24, rest: format!("{} {}", &s[..m.start()], &s[m.end()..]) })
    })
}

fn extract_time(s: &str) -> (Option<TimeFound>, String) {
    let r = res();
    let mut noon = false;
    let s = r.t_noon.replace(s, |_: &Captures| { noon = true; " 12:00 " }).into_owned();
    let s = r.t_midnight.replace(&s, " 00:00 ").into_owned();
    let mut v = first_valid(&r.t_rel, &s, |m| {
        let k = match g(m, 1) { Some(_) => n(m, 1), None => if gs(m, 3) == "quarter" { 15.0 } else { 30.0 } };
        if g(m, 1).is_some() && g(m, 2).is_none() && ![5.0, 10.0, 15.0, 20.0, 25.0].contains(&k) { return None; }
        let (h, mi) = (n(m, 5), g(m, 6).map_or(0.0, |x| x.parse().unwrap_or(0.0)));
        if k > 59.0 || h > 23.0 || mi > 59.0 { return None; }
        Some((h, mi, if matches!(gs(m, 4), "past" | "after") { k } else { -k }, is24(gs(m, 5), h)))
    })
    .or_else(|| first_valid(&r.t_half, &s, |m| (n(m, 1) <= 23.0).then(|| (n(m, 1), 30.0, 0.0, is24(gs(m, 1), n(m, 1))))))
    .or_else(|| first_valid(&r.t_hm, &s, |m| (n(m, 1) <= 23.0 && n(m, 2) <= 59.0).then(|| (n(m, 1), n(m, 2), 0.0, is24(gs(m, 1), n(m, 1))))))
    .or_else(|| first_valid(&r.t_hhmm, &s, |m| {
        let x = gs(m, 1);
        let (h, mi): (f64, f64) = (x[..x.len() - 2].parse().unwrap_or(f64::NAN), x[x.len() - 2..].parse().unwrap_or(f64::NAN));
        (h <= 23.0 && mi <= 59.0).then(|| (h, mi, 0.0, x.len() == 4 && is24(&x[..2], h)))
    }))
    .or_else(|| first_valid(&r.t_h, &s, |m| (n(m, 1) <= 23.0).then(|| (n(m, 1), 0.0, 0.0, true))))
    .or_else(|| first_valid(&r.t_n, &s, |m| (n(m, 1) <= 23.0).then(|| (n(m, 1), 0.0, 0.0, is24(gs(m, 1), n(m, 1))))));
    if noon { if let Some(t) = v.as_mut() { t.h24 = true; } }
    match v { Some(t) => { let rest = t.rest.clone(); (Some(t), rest) } None => (None, s) }
}

/* ---------- the parse ---------- */

/// What a query means. Mirrors the object the page has always used (see `json`).
pub struct Parsed {
    pub raw: String, pub ok: bool, pub live: bool, pub mode: &'static str, pub source: Option<Place>,
    pub typed: String, pub kind: String, pub targets: Vec<(Place, String)>, pub amb: bool,
    pub mer: Option<&'static str>, pub ignored: Vec<String>, pub rel: f64, pub instant: f64,
}

impl Parsed {
    pub fn json(&self) -> String {
        let mut o = String::from("{\"raw\":");
        json::str(&mut o, &self.raw);
        o += &format!(",\"ok\":{},\"live\":{},\"mode\":\"{}\",\"source\":", self.ok, self.live, self.mode);
        match &self.source { Some(p) => p.json(&mut o), None => o += "null" }
        o += ",\"typed\":"; json::str(&mut o, &self.typed);
        o += ",\"kind\":"; json::str(&mut o, &self.kind);
        o += ",\"targets\":[";
        for (i, (p, t)) in self.targets.iter().enumerate() {
            if i > 0 { o.push(','); }
            o += "{\"place\":"; p.json(&mut o); o += ",\"typed\":"; json::str(&mut o, t); o.push('}');
        }
        o += &format!("],\"amb\":{},\"mer\":", self.amb);
        match self.mer { Some(m) => json::str(&mut o, m), None => o += "null" }
        o += ",\"ignored\":"; json::strs(&mut o, &self.ignored);
        o += ",\"rel\":"; json::num(&mut o, self.rel);
        o += ",\"instant\":"; json::num(&mut o, self.instant);
        o.push('}');
        o
    }
}

fn dur_ms(s: &str) -> f64 {
    res().dur_part.captures_iter(s).map(|c| n(&c, 1) * if gs(&c, 2).starts_with('h') { 36e5 } else { 6e4 }).sum()
}

pub fn parse(ix: &Index, raw: &str, now: f64) -> Parsed {
    let mut r = Parsed { raw: raw.into(), ok: false, live: false, mode: "clock", source: None, typed: String::new(), kind: String::new(),
        targets: vec![], amb: false, mer: None, ignored: vec![], rel: 0.0, instant: now };
    read(ix, &mut r, raw, now);
    if r.ok && !(r.instant.abs() <= 8.64e15) { r.ok = false; r.live = false; } // beyond the dates JS can hold: read as nothing
    r
}

fn live(r: &mut Parsed, mode: &'static str) { r.ok = true; r.live = true; r.mode = mode; }

fn read(ix: &Index, r: &mut Parsed, raw: &str, now: f64) {
    let res = res();
    let mut s = norm(raw);
    if s.is_empty() || s == "now" || s == "right now" { return live(r, "now"); }
    if res.p_epoch.is_match(&s) {
        r.ok = true; r.mode = "epoch";
        let v: f64 = s.parse().unwrap_or(f64::NAN);
        r.instant = if s.len() == 10 { v * 1000.0 } else { v };
        r.source = Some(ix.utc.clone()); r.typed = "utc".into(); r.kind = "a".into();
        return;
    }
    if let Some(m) = res.p_iso.captures(&s) {
        let z = gs(&m, 7);
        let off = if z == "z" { 0.0 } else { (if z.starts_with('-') { -1.0 } else { 1.0 }) * (z[1..3].parse::<f64>().unwrap_or(0.0) * 60.0 + z[z.len() - 2..].parse::<f64>().unwrap_or(0.0)) };
        r.ok = true;
        r.instant = date_utc(n(&m, 1), n(&m, 2) - 1.0, n(&m, 3), n(&m, 4), n(&m, 5), g(&m, 6).map_or(0.0, |x| x.parse().unwrap_or(0.0))) - off * 60000.0;
        let o = off as i32;
        r.source = Some(if off != 0.0 { fixed_place(o) } else { ix.utc.clone() });
        r.typed = if off != 0.0 { off_token(o) } else { "utc".into() };
        r.kind = "a".into();
        return;
    }
    let (hits, rest) = extract_zones(ix, &s);
    s = rest;
    if let Some(h) = hits.first() {
        r.source = Some(h.place.clone()); r.typed = h.typed.clone(); r.kind = h.kind.clone();
        r.targets = hits[1..].iter().map(|h| (h.place.clone(), h.typed.clone())).collect();
    }
    let src = r.source.clone().unwrap_or_else(|| ix.local.clone()).zone;
    s = words(&s);
    for (re, sign) in [(&res.r_nowpm, 0.0), (&res.r_in, 1.0), (&res.r_later, 1.0), (&res.r_ago, -1.0)] {
        let Some(x) = re.captures(&s) else { continue };
        let ms = if sign != 0.0 { sign * dur_ms(gs(&x, 1)) } else { (if gs(&x, 1) == "-" { -1.0 } else { 1.0 }) * dur_ms(gs(&x, 2)) };
        r.rel = ms; r.instant = now + ms;
        r.ignored = leftovers(&s.replacen(gs(&x, 0), " ", 1));
        return live(r, "rel");
    }
    if res.now.is_match(&s) { r.ignored = leftovers(&res.now.replace(&s, " ")); return live(r, "now"); }
    let today = wall(&src, now);
    let dt = extract_date(&s, &today);
    s = dt.rest;
    s = replace_where(&res.hm, &s, true, |c, rest| (!res.hm_not.is_match(rest)).then(|| c.get(0).unwrap().end()),
        |c, _| if n(c, 1) <= 23.0 { format!("{}:{}", gs(c, 1), gs(c, 2)) } else { gs(c, 0).to_string() });
    let mw = extract_mer(&s);
    s = mw.rest;
    let (tm, rest) = extract_time(&s);
    s = rest;
    r.ignored = leftovers(&s);
    if tm.is_none() && dt.date.is_none() {
        if hits.is_empty() && !r.ignored.is_empty() { return; }
        return live(r, "now");
    }
    let [y, mo, d] = dt.date.unwrap_or([today.y, today.mo, today.d]);
    r.ok = true;
    let Some(tm) = tm else {
        r.mode = "date";
        r.instant = to_instant(&src, y, mo, d, today.h, today.mi);
        return;
    };
    let mer = mw.mer.or(dt.mer);
    let mut h = tm.h;
    if mw.night && mw.mer.is_none() { if h == 12.0 { h = 0.0 } else if h > 4.0 && h < 12.0 { h += 12.0 } }
    else if let Some(m) = mer { if m == "pm" && h < 12.0 { h += 12.0 } else if m == "am" && h == 12.0 { h = 0.0 } }
    else if !tm.h24 && (1.0..=12.0).contains(&h) { r.amb = true; }
    r.mer = Some(if h >= 12.0 { "pm" } else { "am" });
    let (mut total, mut shift) = (h * 60.0 + tm.mi + tm.delta, 0.0);
    while total < 0.0 { total += 1440.0; shift -= 1.0; }
    while total >= 1440.0 { total -= 1440.0; shift += 1.0; }
    r.instant = to_instant(&src, y, mo, d + shift, (total / 60.0).floor(), total % 60.0);
}

/* ---------- the am/pm buttons and adding cities ---------- */

/// The query with its am or pm switched to `m`: any marker is taken off, and `m` put after the last number.
pub fn set_mer(text: &str, m: &str) -> String {
    let r = res();
    let cs = |s: &str, i: usize| s[i..].chars().next();
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic());
    // "5pm", "5 p.m.", "5 a" → "5", trying the longer forms first as the JS pattern did
    let s = replace_where(&r.sm_ampm, text, true, |c, _| {
        let j = c.get(2).unwrap().end();
        let mut longs = Vec::new();
        for dot in [true, false] {
            let mut k = j;
            if dot { if cs(text, k) == Some('.') { k += 1 } else { continue } }
            for sp in [true, false] {
                let mut q = k;
                if sp { match cs(text, q) { Some(w) if js_ws(w) => q += w.len_utf8(), _ => continue } }
                if !matches!(cs(text, q), Some('m' | 'M')) { continue; }
                q += 1;
                if cs(text, q) == Some('.') { longs.push(q + 1); }
                longs.push(q);
            }
        }
        longs.into_iter().chain([j]).find(|&e| !letter(cs(text, e)))
    }, |c, _| gs(c, 1).to_string());
    let s = replace_where(&r.sm_word, &s, true, |c, rest| (!letter(rest.chars().next())).then(|| c.get(0).unwrap().end()), |_, _| String::new());
    let s = s.trim_matches(js_ws);
    // the last number, with its minutes if it has them: nothing but non-digits may follow it
    let b = s.as_bytes();
    match b.iter().rposition(|c| c.is_ascii_digit()) {
        None => format!("{s} {m}"),
        Some(last) => {
            let mut start = last;
            while start > 0 && b[start - 1].is_ascii_digit() { start -= 1; }
            if last + 1 - start == 2 && start >= 2 && b[start - 1] == b':' && b[start - 2].is_ascii_digit() {
                start -= 1;
                while start > 0 && b[start - 1].is_ascii_digit() { start -= 1; }
            }
            format!("{}{} {}{}", &s[..start], &s[start..=last], m, &s[last + 1..])
        }
    }
}

/// The place a name refers to, for adding a city.
pub fn resolve_place(ix: &Index, text: &str) -> Option<Place> {
    let s = norm(text);
    if s.is_empty() { return None; }
    extract_zones(ix, &s).0.into_iter().next().map(|h| h.place)
}
