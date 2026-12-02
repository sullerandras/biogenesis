//! `java.lang.Math`, with Java's exact results. Names carry the Java parameter types.
use super::fdlibm;

#[inline(always)]
pub fn sin_d(x: f64) -> f64 {
    fdlibm::sin(x)
}
#[inline(always)]
pub fn cos_d(x: f64) -> f64 {
    fdlibm::cos(x)
}
#[inline(always)]
pub fn atan2_dd(y: f64, x: f64) -> f64 {
    fdlibm::atan2(y, x)
}
#[inline(always)]
pub fn pow_dd(x: f64, y: f64) -> f64 {
    fdlibm::pow(x, y)
}
#[inline(always)]
pub fn log10_d(x: f64) -> f64 {
    fdlibm::log10(x)
}
#[inline(always)]
pub fn sqrt_d(x: f64) -> f64 {
    x.sqrt()
}
#[inline(always)]
pub fn ceil_d(x: f64) -> f64 {
    x.ceil()
}
#[inline(always)]
pub fn floor_d(x: f64) -> f64 {
    x.floor()
}
#[inline(always)]
pub fn abs_d(x: f64) -> f64 {
    x.abs()
}
#[inline(always)]
pub fn abs_i(x: i32) -> i32 {
    x.wrapping_abs()
}
#[inline(always)]
pub fn min_ii(a: i32, b: i32) -> i32 {
    if a <= b {
        a
    } else {
        b
    }
}
#[inline(always)]
pub fn max_ii(a: i32, b: i32) -> i32 {
    if a >= b {
        a
    } else {
        b
    }
}
/// `Math.min(double, double)`: NaN if either is NaN, and -0.0 is smaller than 0.0.
#[inline(always)]
pub fn min_dd(a: f64, b: f64) -> f64 {
    if a != a {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.to_bits() == (-0.0f64).to_bits() {
        return b;
    }
    if a <= b {
        a
    } else {
        b
    }
}
/// `Math.max(double, double)`: NaN if either is NaN, and 0.0 is larger than -0.0.
#[inline(always)]
pub fn max_dd(a: f64, b: f64) -> f64 {
    if a != a {
        return a;
    }
    if a == 0.0 && b == 0.0 && a.to_bits() == (-0.0f64).to_bits() {
        return b;
    }
    if a >= b {
        a
    } else {
        b
    }
}
/// `Math.round(double)`: nearest long, ties towards positive infinity.
#[inline(always)]
pub fn round_d(a: f64) -> i64 {
    if a != a {
        return 0;
    }
    let r = a.floor();
    if a - r >= 0.5 {
        (r + 1.0) as i64
    } else {
        r as i64
    }
}
/// `Math.round(float)`: nearest int, ties towards positive infinity.
#[inline(always)]
pub fn round_f(a: f32) -> i32 {
    if a != a {
        return 0;
    }
    let r = a.floor();
    if a - r >= 0.5 {
        (r + 1.0) as i32
    } else {
        r as i32
    }
}
