//! Number conversions: the exact behaviour of Jaxen 1.1.1 on Java, and the
//! XPath 1.0 ones for standard mode.

/// Jaxen's `StringFunction.stringValue(double)`: zero is "0" (also -0),
/// otherwise a `DecimalFormat` without grouping, without exponent and with at
/// most 32 fraction digits (rounded half-even on the exact binary value).
pub fn format_number(d: f64) -> String {
    if d == 0.0 {
        return "0".to_string();
    }
    if d.is_nan() {
        return "NaN".to_string();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() };
    }
    // Rust's Display gives the shortest round-tripping digits without an
    // exponent, which is what DecimalFormat does as well.
    let s = format!("{}", d);
    let fraction_digits = s.find('.').map(|p| s.len() - p - 1).unwrap_or(0);
    if fraction_digits <= 32 {
        return s;
    }
    let mut r = format!("{:.32}", d);
    while r.ends_with('0') {
        r.pop();
    }
    if r.ends_with('.') {
        r.pop();
    }
    r
}

/// `new Double(String)` as used by Jaxen's `NumberFunction`: leading and
/// trailing characters `<= ' '` are trimmed, an optional sign, `NaN`,
/// `Infinity`, or a decimal number with optional exponent and an optional
/// `f`/`F`/`d`/`D` suffix. Anything else (including Java's hexadecimal
/// floating point syntax, which is not supported here) gives NaN.
pub fn parse_java_double(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c <= ' ');
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let value = match body {
        "NaN" => return f64::NAN,
        "Infinity" => f64::INFINITY,
        _ => {
            let body = body.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(body);
            let bytes = body.as_bytes();
            let mut i = 0;
            let int_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let mut digits = i - int_start;
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                let frac_start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                digits += i - frac_start;
            }
            if digits == 0 {
                return f64::NAN;
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
                let exp_start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == exp_start {
                    return f64::NAN;
                }
            }
            if i != bytes.len() {
                return f64::NAN;
            }
            match body.parse::<f64>() {
                Ok(v) => v,
                Err(_) => return f64::NAN,
            }
        }
    };
    if neg {
        -value
    } else {
        value
    }
}

/// Java's `Math.round(double)` (as a double), used by Jaxen's `round()`;
/// NaN and infinities are passed through by Jaxen before calling it.
pub fn java_round(d: f64) -> f64 {
    if d.is_nan() || d.is_infinite() {
        return d;
    }
    // Math.round is floor(x + 0.5) computed without the precision loss of
    // the addition (Java 7+), saturating to the long range.
    let f = d.floor();
    let r = if d - f >= 0.5 { f + 1.0 } else { f };
    let r = r.clamp(i64::MIN as f64, i64::MAX as f64);
    // Math.round yields a long, so there is no negative zero.
    r + 0.0
}

/// Java's `(int) double` conversion: saturating, NaN becomes 0. This is
/// exactly Rust's `as` conversion.
pub fn to_java_int(d: f64) -> i32 {
    d as i32
}

/// XPath 1.0 `string(number)`: "NaN", "Infinity", "-Infinity", "0" for both
/// zeros, otherwise the shortest decimal that round-trips, without exponent.
pub fn format_xpath_number(d: f64) -> String {
    if d == 0.0 {
        "0".to_string()
    } else if d.is_nan() {
        "NaN".to_string()
    } else if d.is_infinite() {
        if d > 0.0 { "Infinity" } else { "-Infinity" }.to_string()
    } else {
        // Rust's Display never uses an exponent.
        format!("{}", d)
    }
}

/// XPath 1.0 `number(string)`: optional whitespace, an optional minus, a
/// `Number` (`digits`, `digits.`, `digits.digits` or `.digits`), optional
/// whitespace. Anything else is NaN.
pub fn parse_xpath_number(s: &str) -> f64 {
    let t = s.trim_matches([' ', '\t', '\r', '\n']);
    let (neg, body) = match t.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, t),
    };
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    if int.len() + frac.len() == 0 || !all_digits(int) || !all_digits(frac) {
        return f64::NAN;
    }
    let value: f64 = format!("0{}.{}0", int, frac).parse().unwrap_or(f64::NAN);
    if neg {
        -value
    } else {
        value
    }
}

/// XPath 1.0 `round()`: the closest integer, halves rounded towards positive
/// infinity; values in [-0.5, 0) give negative zero.
pub fn xpath_round(d: f64) -> f64 {
    if d.is_nan() || d.is_infinite() {
        return d;
    }
    let f = d.floor();
    let r = if d - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && d < 0.0 {
        -0.0
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_like_jaxen() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(-0.0), "0");
        assert_eq!(format_number(1.5), "1.5");
        assert_eq!(format_number(0.1), "0.1");
        assert_eq!(format_number(1e20), "100000000000000000000");
        assert_eq!(format_number(1e-7), "0.0000001");
        assert_eq!(format_number(1.0 / 3.0), "0.3333333333333333");
        assert_eq!(format_number(1e-39), "0");
        assert_eq!(format_number(-1e-39), "-0");
        assert_eq!(format_number(f64::NAN), "NaN");
        assert_eq!(format_number(f64::NEG_INFINITY), "-Infinity");
    }

    #[test]
    fn parses_like_java() {
        assert_eq!(parse_java_double(" 12 "), 12.0);
        assert_eq!(parse_java_double("12d"), 12.0);
        assert_eq!(parse_java_double("+1"), 1.0);
        assert_eq!(parse_java_double(".5"), 0.5);
        assert_eq!(parse_java_double("5."), 5.0);
        assert_eq!(parse_java_double("1e5"), 1e5);
        assert_eq!(parse_java_double("-Infinity"), f64::NEG_INFINITY);
        assert!(parse_java_double("1e").is_nan());
        assert!(parse_java_double("-").is_nan());
        assert!(parse_java_double("").is_nan());
        assert!(parse_java_double("0x10").is_nan());
        assert!(parse_java_double("inf").is_nan());
        assert!(parse_java_double("1_0").is_nan());
    }

    #[test]
    fn rounds_like_java() {
        assert_eq!(java_round(2.5), 3.0);
        assert_eq!(java_round(-2.5), -2.0);
        assert_eq!(java_round(-0.4).to_bits(), 0.0f64.to_bits());
        assert_eq!(java_round(0.49999999999999994), 0.0);
    }

    #[test]
    fn standard_conversions() {
        assert_eq!(format_xpath_number(1e-39), format!("0.{}1", "0".repeat(38)));
        assert_eq!(format_xpath_number(-0.0), "0");
        assert_eq!(format_xpath_number(2.5), "2.5");
        assert_eq!(parse_xpath_number(" 12 "), 12.0);
        assert_eq!(parse_xpath_number("-.5"), -0.5);
        assert_eq!(parse_xpath_number("5."), 5.0);
        for bad in ["", ".", "-", "+1", "1e5", "12d", "Infinity", "NaN", "1 2", "- 1", "1.2.3"] {
            assert!(parse_xpath_number(bad).is_nan(), "{}", bad);
        }
        assert_eq!(xpath_round(2.5), 3.0);
        assert_eq!(xpath_round(-2.5), -2.0);
        assert_eq!(xpath_round(-0.4).to_bits(), (-0.0f64).to_bits());
        assert_eq!(xpath_round(1e300), 1e300);
    }
}
