//! Counters for the collision path, compiled in with the `prof` feature (exact mode only:
//! they are plain statics). `report()` prints them per frame.
pub static mut T: [u64; 8] = [0; 8];
pub static mut N: [u64; 8] = [0; 8];
/// Births: count, max child/parent size, max (child - parent) size, max reach beyond half
/// the parent, max reach / parent size, children bigger than the parent, max child size.
pub static mut BIRTH: [f64; 7] = [0.0; 7];

pub const MOVE: usize = 0;
pub const CHECK_HIT: usize = 1;
pub const MAY_CONTACT: usize = 2;
pub const CONTACT: usize = 3;
pub const BOUNDS: usize = 4;

pub const QUERIES: usize = 0;
pub const CANDIDATES: usize = 1;
pub const RECT_HITS: usize = 2;
pub const MAYBE: usize = 3;
pub const CONTACTS: usize = 4;
pub const CELLS: usize = 5;

#[inline(always)]
pub fn now() -> u64 {
    #[cfg(all(feature = "prof", target_arch = "x86_64"))]
    unsafe {
        return std::arch::x86_64::_rdtsc();
    }
    #[allow(unreachable_code)]
    0
}
#[inline(always)]
pub fn add_time(_k: usize, _since: u64) {
    #[cfg(feature = "prof")]
    unsafe {
        T[_k] += now().wrapping_sub(_since);
    }
}
#[inline(always)]
pub fn count(_k: usize, _n: u64) {
    #[cfg(feature = "prof")]
    unsafe {
        N[_k] += _n;
    }
}

pub fn report(frames: u64) -> String {
    if !cfg!(feature = "prof") || frames == 0 {
        return String::new();
    }
    unsafe {
        let f = frames as f64;
        let t = |k: usize| T[k] as f64 / T[MOVE].max(1) as f64 * 100.0;
        let b = BIRTH;
        format!("births {:.0}: child/parent size up to {:.2}, child - parent up to {:.0} px, reach beyond half the parent up to {:.0} px, reach/parent up to {:.2}, {:.0} children bigger than the parent, biggest child {:.0} px
", b[0], b[1], b[2], b[3], b[4], b[5], b[6]) + &format!(
            "prof (share of move time): checkHit {:.1}% (fast exit {:.1}%, contact {:.1}%), calculateBounds {:.1}%
             prof per frame: {:.0} queries, {:.1} segments of the other organism per fast exit, {:.0} candidates, {:.0} rectangle hits, {:.0} maybe-contacts, {:.0} contacts
",
            t(CHECK_HIT), t(MAY_CONTACT), t(CONTACT), t(BOUNDS),
            N[QUERIES] as f64 / f, N[5] as f64 / N[CANDIDATES].max(1) as f64, N[CANDIDATES] as f64 / f, N[RECT_HITS] as f64 / f,
            N[MAYBE] as f64 / f, N[CONTACTS] as f64 / f,
        )
    }
}
