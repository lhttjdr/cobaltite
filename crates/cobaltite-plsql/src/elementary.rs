//! The elementary functions of binary numbers: EXP, LN, SIN and the like, and powers.
//!
//! Those of `std` are the C library of the system, which gives another last digit on Windows than on Linux, so the
//! crates `pxfm` and `libm` compute them here, everywhere alike. Which one gives the values of Oracle was measured on
//! Oracle Database Free 23.26.4, with 3000 arguments for each function (docs/evidence/plsql.md, plsql-binary-float):
//! those of `pxfm`, rounded correctly, but for the hyperbolic functions, which Oracle computes by the formulas of
//! fdlibm from an EXP and an EXPM1 of its own accuracy.
//!
//! No other module calls the methods of `f64` for them: the test `only_here` looks for it.

use pxfm::{f_acos, f_asin, f_atan, f_atan2, f_exp, f_pow, f_sin, f_tan};
pub(crate) use pxfm::{f_cos as cos, f_log as ln};

/// These functions never give a -0 (measured: `1 / SINH(x)`, `1 / POWER(x, 3)` and the like of a -0 are Inf), though ATAN2 and
/// POWER look at the sign of a zero they get.
fn unsigned_zero(x: f64) -> f64 {
    x + 0.0
}

/// The function `name` of one argument (SQL Language Reference 19, ch. 7); `None` if it is not one of them.
pub(crate) fn of_one(name: &str, x: f64) -> Option<f64> {
    let result = match name {
        "EXP" => f_exp(x),
        "LN" => ln(x),
        "SIN" => f_sin(x),
        "COS" => cos(x),
        "TAN" => f_tan(x),
        "ASIN" => f_asin(x),
        "ACOS" => f_acos(x),
        "ATAN" => f_atan(x),
        "SINH" => sinh(x),
        "COSH" => cosh(x),
        "TANH" => tanh(x),
        _ => return None,
    };
    Some(unsigned_zero(result))
}

/// A number to the power 0 is 1, also NaN, for which `pxfm` gives NaN. Oracle differs from IEEE 754 for an infinite
/// exponent (measured): of 1 and -1 the power is NaN, not 1, and `POWER(-Inf, Inf)` is -Inf. Of a -0 `POWER(x, -1)` is -Inf.
pub(crate) fn power(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        return 1.0;
    }
    if y.is_infinite() && x.abs() == 1.0 {
        return f64::NAN;
    }
    if x == f64::NEG_INFINITY && y == f64::INFINITY {
        return x;
    }
    unsigned_zero(f_pow(x, y))
}

/// The logarithm of `x` to `base`, as the quotient of two (measured: `LOG(10d, 1000)` is 2.9999999999999996E+000, and
/// `1 / LOG(0d, 2)` Inf).
pub(crate) fn log(base: f64, x: f64) -> f64 {
    unsigned_zero(ln(x) / ln(base))
}

/// By the signs of zeros, as IEEE 754 has it (measured for a -0 `z`: `ATAN2(z, -1d)` and `ATAN2(z, z)` are -pi, `ATAN2(0d, z)` is pi);
/// `-0d` is 0, so `ATAN2(0d, -0d)` is 0.
pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    unsigned_zero(f_atan2(y, x))
}

/// From here on `exp(-|x|)` does not change the result.
const LARGE: f64 = 22.0;

/// Half of `exp(a)`, also where only `exp(a)` is beyond the range.
fn half_exp(a: f64) -> f64 {
    if a < 709.78 {
        0.5 * f_exp(a)
    } else {
        let w = f_exp(0.5 * a);
        0.5 * w * w
    }
}

fn sinh(x: f64) -> f64 {
    let a = x.abs();
    // 2^-28.
    if x.is_nan() || a < 3.725290298461914e-9 {
        return x;
    }
    let result = if a < LARGE {
        let t = libm::expm1(a);
        if a < 1.0 {
            0.5 * (2.0 * t - t * t / (t + 1.0))
        } else {
            0.5 * (t + t / (t + 1.0))
        }
    } else {
        half_exp(a)
    };
    result.copysign(x)
}

fn cosh(x: f64) -> f64 {
    let a = x.abs();
    if a < 0.5 * std::f64::consts::LN_2 {
        let t = libm::expm1(a);
        1.0 + t * t / (2.0 * (1.0 + t))
    } else if a < LARGE {
        let t = f_exp(a);
        0.5 * t + 0.5 / t
    } else {
        half_exp(a)
    }
}

fn tanh(x: f64) -> f64 {
    let a = x.abs();
    // 2^-55.
    if x.is_nan() || a < 2.7755575615628914e-17 {
        return x;
    }
    let result = if a >= LARGE {
        1.0
    } else if a >= 1.0 {
        1.0 - 2.0 / (libm::expm1(2.0 * a) + 2.0)
    } else {
        let t = libm::expm1(-2.0 * a);
        -t / (t + 2.0)
    };
    result.copysign(x)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// The other sources of the crate do not call the functions of `std` which the C library of the system computes.
    #[test]
    fn only_here() {
        let of_std = ["exp", "exp_m1", "exp2", "ln", "ln_1p", "log", "log2", "log10", "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "powf", "cbrt", "hypot"];
        let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        let (mut found, mut files) = (Vec::new(), 0);
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                files += 1;
                for (i, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                    let calls = |f: &&str| line.contains(&format!(".{f}(")) || line.contains(&format!("f64::{f}"));
                    found.extend(of_std.iter().filter(|f| calls(f)).map(|f| format!("{}:{}: {f}", path.display(), i + 1)));
                }
            }
        }
        assert!(files > 10 && found.is_empty(), "{files} files: {found:#?}");
    }
}
