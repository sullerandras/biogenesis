//! Hand-written runtime that makes the translated Java code behave exactly like Java.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod bounds;
pub mod color;
pub mod fdlibm;
pub mod gc;
pub mod geom;
pub mod jmath;
pub mod jref;
pub mod jstr;
pub mod random;
pub mod touch;

pub use color::Color;
pub use gc::GcHeader;
pub use geom::{Dimension, Line2D, Point, Point2D, Rectangle, Vector2D};
pub use jref::JRef;
pub use jstr::JStr;
pub use random::{rng, JavaRandom};

/// Java integer division: wraps on `MIN / -1`, panics on division by zero like Java throws.
pub trait JDiv: Copy {
    fn jdiv(self, o: Self) -> Self;
    fn jrem(self, o: Self) -> Self;
}
impl JDiv for i32 {
    #[inline(always)]
    fn jdiv(self, o: i32) -> i32 {
        if o == 0 {
            arithmetic_exception()
        }
        self.wrapping_div(o)
    }
    #[inline(always)]
    fn jrem(self, o: i32) -> i32 {
        if o == 0 {
            arithmetic_exception()
        }
        self.wrapping_rem(o)
    }
}
impl JDiv for i64 {
    #[inline(always)]
    fn jdiv(self, o: i64) -> i64 {
        if o == 0 {
            arithmetic_exception()
        }
        self.wrapping_div(o)
    }
    #[inline(always)]
    fn jrem(self, o: i64) -> i64 {
        if o == 0 {
            arithmetic_exception()
        }
        self.wrapping_rem(o)
    }
}
#[inline(always)]
pub fn jdiv<T: JDiv>(a: T, b: T) -> T {
    a.jdiv(b)
}
#[inline(always)]
pub fn jrem<T: JDiv>(a: T, b: T) -> T {
    a.jrem(b)
}
#[cold]
#[inline(never)]
fn arithmetic_exception() -> ! {
    panic!("java.lang.ArithmeticException: / by zero")
}

/// `field = new T[n]` for one array of a packed group: Java gives a fresh zeroed array.
/// All arrays of a group are always created together with the same length, so the group
/// vector is resized once and each `new` zeroes its own field.
#[macro_export]
macro_rules! pack_new {
    ($vec:expr, $ty:ident, $field:ident, $n:expr, $zero:expr) => {{
        let __n = ($n) as usize;
        let __v = &mut $vec;
        if __v.len() != __n {
            __v.clear();
            __v.resize(__n, $ty::ZERO);
        } else {
            for __e in __v.iter_mut() {
                __e.$field = $zero;
            }
        }
    }};
}
pub use pack_new;

/// Stand-ins for the GUI and network classes the simulation code mentions.
#[derive(Clone, Copy, PartialEq)]
pub struct VisibleWorldInterface;
impl VisibleWorldInterface {
    pub const NULL: VisibleWorldInterface = VisibleWorldInterface;
}

/// Biological corridors (network links between programs) are not ported.
#[derive(Clone, Copy)]
pub struct OutCorridor;
impl OutCorridor {
    pub const NULL: OutCorridor = OutCorridor;
    #[inline(always)]
    pub fn is_null(self) -> bool {
        true
    }
    #[inline(always)]
    pub fn canSendOrganism_(_c: OutCorridor) -> bool {
        false
    }
    #[inline(always)]
    pub fn sendOrganism_O<T>(_c: OutCorridor, _o: JRef<T>) -> bool {
        false
    }
}

pub mod jlang {
    use super::JStr;
    pub fn Integer_toHexString_i(v: i32) -> JStr {
        JStr::owned(format!("{:x}", v as u32))
    }
    pub fn Integer_toString_i(v: i32) -> JStr {
        JStr::owned(v.to_string())
    }
}
