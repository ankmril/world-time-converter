//! JavaScript's date arithmetic, reproduced so the core's answers match what the page computed before it was ported:
//! `Date.UTC` (including its rule that years 0–99 mean 1900–1999), the UTC fields of an instant, and how JavaScript
//! writes a number as text. Instants are milliseconds since 1970 as f64, like JS numbers; NaN marks an invalid one.

pub const DAY: f64 = 864e5;
const MAX_T: f64 = 8.64e15; // the largest instant a JS Date can hold

/// Days since 1970-01-01 for a civil date (month 1–12), from Howard Hinnant's algorithm.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// The civil date (year, month 1–12, day) for a count of days since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

/// `Date.UTC(y, mo, d, h, mi, s)`: months from 0, every field may overflow into the next, years 0–99 mean 1900–1999.
pub fn date_utc(y: f64, mo: f64, d: f64, h: f64, mi: f64, s: f64) -> f64 {
    if ![y, mo, d, h, mi, s].iter().all(|v| v.is_finite()) {
        return f64::NAN;
    }
    let y = y.trunc();
    let y = if (0.0..=99.0).contains(&y) { 1900.0 + y } else { y };
    let (mo, d) = (mo.trunc(), d.trunc());
    let ym = y + (mo / 12.0).floor();
    if ym.abs() > 1e6 {
        return f64::NAN;
    }
    let day = days_from_civil(ym as i64, mo.rem_euclid(12.0) as i64 + 1, 1) as f64 + d - 1.0;
    let t = day * DAY + h.trunc() * 3.6e6 + mi.trunc() * 6e4 + s.trunc() * 1e3;
    if t.is_finite() && t.abs() <= MAX_T { t } else { f64::NAN }
}

/// The UTC fields of an instant, as `getUTCFullYear()`, `getUTCMonth()` (0–11), `getUTCDate()`, `getUTCHours()`,
/// `getUTCMinutes()` and `getUTCDay()` (0 is Sunday) would give them. NaN fields for an invalid instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Utc { pub y: f64, pub mo: f64, pub d: f64, pub h: f64, pub mi: f64, pub wd: f64 }

pub fn utc(t: f64) -> Utc {
    if !t.is_finite() || t.abs() > MAX_T {
        let n = f64::NAN;
        return Utc { y: n, mo: n, d: n, h: n, mi: n, wd: n };
    }
    let day = (t / DAY).floor();
    let ms = t - day * DAY;
    let (y, m, d) = civil_from_days(day as i64);
    Utc {
        y: y as f64, mo: (m - 1) as f64, d: d as f64,
        h: (ms / 3.6e6).floor(), mi: (ms % 3.6e6 / 6e4).floor(),
        wd: (day as i64 + 4).rem_euclid(7) as f64,
    }
}

/// A number written the way JavaScript's `String(n)` writes it, for the values the app uses.
pub fn js_num(x: f64) -> String {
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity" } else { "-Infinity" }.into(); }
    if x == 0.0 { return "0".into(); } // also -0
    if x.fract() == 0.0 && x.abs() < 1e21 { return format!("{x:.0}"); }
    format!("{x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_utc_matches_js() {
        assert_eq!(date_utc(2025.0, 11.0, 11.0, 0.0, 0.0, 0.0), 1_765_411_200_000.0);
        assert_eq!(date_utc(2026.0, 12.0, 1.0, 0.0, 0.0, 0.0), date_utc(2027.0, 0.0, 1.0, 0.0, 0.0, 0.0)); // month overflow
        assert_eq!(date_utc(2024.0, 2.0, 0.0, 0.0, 0.0, 0.0), date_utc(2024.0, 1.0, 29.0, 0.0, 0.0, 0.0)); // day 0 = last of previous month
        assert_eq!(date_utc(50.0, 0.0, 1.0, 0.0, 0.0, 0.0), date_utc(1950.0, 0.0, 1.0, 0.0, 0.0, 0.0)); // 0–99 quirk
        assert_eq!(date_utc(1969.0, 11.0, 31.0, 23.0, 59.0, 0.0), -60_000.0);
        assert!(date_utc(f64::NAN, 0.0, 1.0, 0.0, 0.0, 0.0).is_nan());
        assert!(date_utc(2026.0, 0.0, 1e12, 0.0, 0.0, 0.0).is_nan()); // past the largest Date
    }
    #[test]
    fn utc_fields() {
        let u = utc(1_765_456_200_000.0); // Thu 11 Dec 2025 12:30 UTC
        assert_eq!((u.y, u.mo, u.d, u.h, u.mi, u.wd), (2025.0, 11.0, 11.0, 12.0, 30.0, 4.0));
        let u = utc(-1.0);
        assert_eq!((u.y, u.mo, u.d, u.h, u.mi, u.wd), (1969.0, 11.0, 31.0, 23.0, 59.0, 3.0));
    }
    #[test]
    fn numbers_as_js_writes_them() {
        assert_eq!(js_num(82.5), "82.5");
        assert_eq!(js_num(-118.24), "-118.24");
        assert_eq!(js_num(1_765_456_200_000.0), "1765456200000");
        assert_eq!(js_num(-0.0), "0");
    }
}
