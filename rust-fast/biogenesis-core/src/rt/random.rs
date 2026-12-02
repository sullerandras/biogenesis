//! `java.util.Random`, bit for bit, and the "current random generator" of the simulation.
//!
//! The Java code uses one global generator (`Utils.random`). Here `rng()` returns the
//! generator the current thread should use: the world's generator normally, or the private
//! generator of the task the thread is running in parallel mode (see `parallel.rs`). The
//! translated code is the same in both cases.
use std::cell::Cell;

const MULT: u64 = 0x5DEECE66D;
const ADD: u64 = 0xB;
const MASK: u64 = (1 << 48) - 1;

#[derive(Clone, Copy, Debug)]
pub struct JavaRandom {
    pub seed: u64,
}

impl JavaRandom {
    pub const fn new(seed: i64) -> JavaRandom {
        JavaRandom { seed: (seed as u64 ^ MULT) & MASK }
    }
    pub fn setSeed_j(&mut self, seed: i64) {
        self.seed = (seed as u64 ^ MULT) & MASK;
    }
    #[inline(always)]
    pub fn next(&mut self, bits: u32) -> i32 {
        self.seed = (self.seed.wrapping_mul(MULT).wrapping_add(ADD)) & MASK;
        (self.seed >> (48 - bits)) as i32
    }
    #[inline(always)]
    pub fn nextInt_(&mut self) -> i32 {
        self.next(32)
    }
    #[inline(always)]
    pub fn nextInt_i(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            bad_bound()
        }
        let mut r = self.next(31);
        let m = bound.wrapping_sub(1);
        if bound & m == 0 {
            r = ((bound as i64).wrapping_mul(r as i64) >> 31) as i32;
        } else {
            let mut u = r;
            loop {
                r = u % bound;
                if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                    break;
                }
                u = self.next(31);
            }
        }
        r
    }
    #[inline(always)]
    pub fn nextLong_(&mut self) -> i64 {
        ((self.next(32) as i64) << 32).wrapping_add(self.next(32) as i64)
    }
    #[inline(always)]
    pub fn nextBoolean_(&mut self) -> bool {
        self.next(1) != 0
    }
    #[inline(always)]
    pub fn nextDouble_(&mut self) -> f64 {
        let a = (self.next(26) as i64) << 27;
        let b = self.next(27) as i64;
        (a + b) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

#[cold]
#[inline(never)]
fn bad_bound() -> ! {
    panic!("java.lang.IllegalArgumentException: bound must be positive")
}

/// The world's generator (Java's `Utils.random`).
pub static mut WORLD_RNG: JavaRandom = JavaRandom::new(0);

thread_local! {
    /// The generator of the task this thread is running, or null.
    static TASK_RNG: Cell<*mut JavaRandom> = const { Cell::new(std::ptr::null_mut()) };
}

/// The random generator the simulation code on this thread must use.
#[inline(always)]
pub fn rng() -> &'static mut JavaRandom {
    let p = TASK_RNG.get();
    unsafe {
        if p.is_null() {
            &mut *std::ptr::addr_of_mut!(WORLD_RNG)
        } else {
            &mut *p
        }
    }
}

/// Makes `rng()` on this thread return `r` (null: the world's generator again).
#[inline]
pub fn set_task_rng(r: *mut JavaRandom) {
    TASK_RNG.set(r);
}

/// SplitMix64, used to derive independent task seeds from one frame seed.
#[inline]
pub fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
