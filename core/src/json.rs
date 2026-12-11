//! Just enough JSON writing for the results the core hands to the page.

use crate::time::js_num;

/// A JSON string, quoted and escaped.
pub fn str(o: &mut String, s: &str) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

/// A JSON number; null where JSON has no number (NaN, infinity).
pub fn num(o: &mut String, x: f64) {
    if x.is_finite() { o.push_str(&js_num(x)) } else { o.push_str("null") }
}

/// A JSON array of strings.
pub fn strs<S: AsRef<str>>(o: &mut String, xs: &[S]) {
    o.push('[');
    for (i, x) in xs.iter().enumerate() {
        if i > 0 { o.push(','); }
        str(o, x.as_ref());
    }
    o.push(']');
}
