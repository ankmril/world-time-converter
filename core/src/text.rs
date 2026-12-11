//! The clock, date and duration strings the page shows. `h24` picks the 24-hour clock over the 12-hour one.

use crate::data::{MON, WD};
use crate::time::js_num;

/// A number with at least two digits: 5 → "05".
pub fn pad(n: f64) -> String {
    let s = js_num(n);
    if s.chars().count() < 2 { format!("0{s}") } else { s }
}

/// A time as its digits and its am/pm marker: ("4:05", "pm"), or ("16:05", "") on the 24-hour clock.
pub fn time_parts(h: f64, mi: f64, h24: bool) -> (String, &'static str) {
    if h24 { return (pad(h) + ":" + &pad(mi), ""); }
    let h12 = h % 12.0;
    let h12 = if h12 == 0.0 || h12.is_nan() { 12.0 } else { h12 };
    (js_num(h12) + ":" + &pad(mi), if h < 12.0 { "am" } else { "pm" })
}

pub fn time_str(h: f64, mi: f64, h24: bool) -> String {
    let (t, m) = time_parts(h, mi, h24);
    if m.is_empty() { t } else { t + " " + m }
}

/// "Thu 11 Dec", with the year added when it isn't this year.
pub fn date_str(y: f64, mo: f64, d: f64, wd: f64, this_year: f64) -> String {
    let name = |list: &[&'static str], i: f64| if i >= 0.0 && (i as usize) < list.len() { list[i as usize] } else { "undefined" };
    let mut s = format!("{} {} {}", name(&WD, wd), js_num(d), name(&MON, mo));
    if y != this_year { s += &format!(" {}", js_num(y)); }
    s
}

/// A length of time in words: "3 hours 5 minutes", "1 hour", "0 minutes".
pub fn dur_str(ms: f64) -> String {
    let t = (ms.abs() / 6e4).round();
    let (h, m) = ((t / 60.0).floor(), t % 60.0);
    let mut o = Vec::new();
    if h != 0.0 { o.push(format!("{} {}", js_num(h), if h == 1.0 { "hour" } else { "hours" })); }
    if m != 0.0 || h == 0.0 { o.push(format!("{} {}", js_num(m), if m == 1.0 { "minute" } else { "minutes" })); }
    o.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_strings() {
        assert_eq!(time_str(0.0, 5.0, false), "12:05 am");
        assert_eq!(time_str(16.0, 30.0, false), "4:30 pm");
        assert_eq!(time_str(9.0, 0.0, true), "09:00");
        assert_eq!(date_str(2026.0, 11.0, 11.0, 5.0, 2026.0), "Fri 11 Dec");
        assert_eq!(date_str(2027.0, 0.0, 1.0, 5.0, 2026.0), "Fri 1 Jan 2027");
        assert_eq!(dur_str(3.0 * 3.6e6 + 6e4), "3 hours 1 minute");
        assert_eq!(dur_str(-1.0), "0 minutes");
    }
}
