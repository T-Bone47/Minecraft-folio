//! JavaScript-compatible numeric helpers so ported physics and telemetry
//! match Node/V8 semantics on NaN, signed zero, clamping, and rounding.

#[inline]
pub(crate) fn js_clamp(n: f64, a: f64, b: f64) -> f64 {
    if n.is_nan() || a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        let min_bn = if n < b || (n == 0.0 && b == 0.0 && n.is_sign_negative()) {
            n
        } else {
            b
        };
        if min_bn > a || (min_bn == 0.0 && a == 0.0 && min_bn.is_sign_positive()) {
            min_bn
        } else {
            a
        }
    }
}

#[inline]
pub(crate) fn js_sign(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        x
    } else if x > 0.0 {
        1.0
    } else {
        -1.0
    }
}

#[inline]
pub(crate) fn js_math_round(x: f64) -> f64 {
    if !x.is_finite() || x == x.trunc() {
        return x;
    }
    let floor = x.floor();
    let r = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if r == 0.0 && x < 0.0 { -0.0 } else { r }
}

#[inline]
pub(crate) fn round_decimals(x: f64, decimals: i32) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let formatted = format_fixed(x, decimals.max(0) as usize);
    let parsed: f64 = formatted.parse().unwrap_or(x);
    if parsed == 0.0 { 0.0 } else { parsed }
}

#[inline]
pub(crate) fn format_fixed(x: f64, decimals: usize) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".to_string()
        } else if x.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    // Check for exact halfway tie in binary-to-decimal for small decimals:
    // Format with extra precision to detect exact "...50000000000000" ties so halves round away from zero like JS toFixed.
    let s = format!("{x:.decimals$}");
    if x != 0.0
        && x.abs() < 1e12
        && let Ok(rounded_val) = s.parse::<f64>()
    {
        // Only an exact tie if rounded_val differs from x by exact 0.5 * 10^-decimals,
        // which can only happen when x * 2^(decimals+1) is an integer (since 10^-d = 2^-d * 5^-d).
        let pow2 = (1_u64 << (decimals + 1)) as f64;
        if (x * pow2).fract() == 0.0 {
            let step = 10_f64.powi(-(decimals as i32));
            let diff = (x.abs() - rounded_val.abs()).abs();
            // If exact tie and round-to-even rounded toward zero, bump away from zero
            if (diff - 0.5 * step).abs() < 1e-15 && rounded_val.abs() < x.abs() {
                let bumped = if x > 0.0 {
                    rounded_val + step
                } else {
                    rounded_val - step
                };
                return format!("{bumped:.decimals$}");
            }
        }
    }
    if s == "-0" || s.starts_with("-0.") && s.trim_start_matches("-0.").chars().all(|c| c == '0') {
        return format!("{:.decimals$}", 0.0);
    }
    s
}
