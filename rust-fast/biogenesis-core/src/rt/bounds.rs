//! `Organism.calculateBounds()`: rotates the organism's shape by its angle into world-oriented
//! segments and updates its bounding box. It runs for every moving organism every frame.
//!
//! The kernel does one segment (two points, four coordinates) per step in one 256-bit
//! register and folds the bounding box into the same pass. It needs AVX and SSE4.1, which
//! are detected when the program runs; other CPUs use the translated Java loop. Results are
//! the same as Java's: the multiplications and additions are done in the same order with no
//! fused multiply-add, and the one case where x86's double-to-int conversion differs from
//! Java's `(int)` cast (NaN or overflow, which x86 reports as 0x80000000) is detected and
//! sent to the Java loop.
use crate::gen::{Organism, OrganismSeg, OrganismShape};
use crate::rt::{fdlibm, jmath, JRef};

// The kernel depends on this layout (see the packed groups in tools/j2r).
const _: () = {
    assert!(std::mem::size_of::<OrganismShape>() == 32);
    assert!(std::mem::size_of::<OrganismSeg>() == 24);
    assert!(std::mem::offset_of!(OrganismShape, _startPointX) == 0);
    assert!(std::mem::offset_of!(OrganismShape, _startPointY) == 4);
    assert!(std::mem::offset_of!(OrganismShape, _endPointX) == 8);
    assert!(std::mem::offset_of!(OrganismShape, _endPointY) == 12);
    assert!(std::mem::offset_of!(OrganismSeg, x1) == 8);
    assert!(std::mem::offset_of!(OrganismSeg, y1) == 12);
    assert!(std::mem::offset_of!(OrganismSeg, x2) == 16);
    assert!(std::mem::offset_of!(OrganismSeg, y2) == 20);
};

/// Rotates `n` shapes into segments. Returns (min x, max x, min y, max y) of the rotated
/// points, or None if a coordinate was NaN or out of the int range.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx,sse4.1")]
unsafe fn rotate_avx(
    shape: *const OrganismShape,
    seg: *mut OrganismSeg,
    n: usize,
    sin: f64,
    cos: f64,
) -> Option<(i32, i32, i32, i32)> {
    use std::arch::x86_64::*;
    let cs = _mm256_setr_pd(cos, sin, cos, sin);
    let sc = _mm256_setr_pd(sin, cos, sin, cos);
    let sentinel = _mm_set1_epi32(i32::MIN);
    let mut bad = _mm_setzero_si128();
    let mut min = _mm_set1_epi32(i32::MAX);
    let mut max = _mm_set1_epi32(i32::MIN);
    for i in 0..n {
        // (sx, sy, ex, ey) as doubles
        let p = _mm256_cvtepi32_pd(_mm_loadu_si128(shape.add(i) as *const __m128i));
        let a = _mm256_mul_pd(p, cs); // sx*cos, sy*sin, ex*cos, ey*sin
        let b = _mm256_mul_pd(p, sc); // sx*sin, sy*cos, ex*sin, ey*cos
        let x = _mm256_hsub_pd(a, a); // sx*cos - sy*sin (twice), ex*cos - ey*sin (twice)
        let y = _mm256_hadd_pd(b, b); // sx*sin + sy*cos (twice), ex*sin + ey*cos (twice)
        let r = _mm256_cvttpd_epi32(_mm256_unpacklo_pd(x, y)); // x1, y1, x2, y2
        bad = _mm_or_si128(bad, _mm_cmpeq_epi32(r, sentinel));
        _mm_storeu_si128((seg.add(i) as *mut u8).add(8) as *mut __m128i, r);
        min = _mm_min_epi32(min, r);
        max = _mm_max_epi32(max, r);
    }
    if _mm_movemask_epi8(bad) != 0 {
        return None;
    }
    // lanes 0 and 2 are x, lanes 1 and 3 are y
    let min = _mm_min_epi32(min, _mm_shuffle_epi32(min, 0b01_00_11_10));
    let max = _mm_max_epi32(max, _mm_shuffle_epi32(max, 0b01_00_11_10));
    Some((
        _mm_cvtsi128_si32(min),
        _mm_cvtsi128_si32(max),
        _mm_extract_epi32(min, 1),
        _mm_extract_epi32(max, 1),
    ))
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn has_avx() -> bool {
    // std caches the CPUID result: this is a load and two bit tests.
    std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("sse4.1")
}

impl Organism {
    /// Calculates the position of all organism points in the world, depending on its
    /// rotation, and the bounding rectangle of the organism.
    pub unsafe fn calculateBounds(this: JRef<Organism>) {
        let t0 = crate::prof::now();
        Self::calculate_bounds_inner(this);
        crate::prof::add_time(crate::prof::BOUNDS, t0);
    }

    #[inline(always)]
    unsafe fn calculate_bounds_inner(this: JRef<Organism>) {
        #[cfg(target_arch = "x86_64")]
        {
            let o = &mut *this.0;
            let n = o._segments;
            if n > 0
                && n as usize <= o.__seg.len()
                && n as usize <= o.__shape.len()
                && o._dCenterX == o._dCenterX
                && o._dCenterY == o._dCenterY
                && has_avx()
            {
                // Many organisms don't turn from one call to the next: the sine and cosine of
                // the same angle (same bits) are kept (`__trig` = angle, sine, cosine).
                let (sin, cos) = if o.__trig[0].to_bits() == o._theta.to_bits() {
                    (o.__trig[1], o.__trig[2])
                } else {
                    let (s, c) = fdlibm::sin_cos(o._theta);
                    o.__trig = [o._theta, s, c];
                    (s, c)
                };
                if let Some((min_x, max_x, min_y, max_y)) =
                    rotate_avx(o.__shape.as_ptr(), o.__seg.as_mut_ptr(), n as usize, sin, cos)
                {
                    // Java folds min/max over `x + _dCenterX` as doubles, starting from
                    // Double.MAX_VALUE and Double.MIN_VALUE (the smallest positive double, as in
                    // the Java source). Adding the same double to ints keeps their order, so
                    // the fold over all points equals the fold over the int extremes.
                    let left = jmath::min_dd(f64::MAX, min_x as f64 + o._dCenterX);
                    let right = jmath::max_dd(4.9E-324, max_x as f64 + o._dCenterX);
                    let top = jmath::min_dd(f64::MAX, min_y as f64 + o._dCenterY);
                    let bottom = jmath::max_dd(4.9E-324, max_y as f64 + o._dCenterY);
                    o.__super.setBounds_iiii(
                        left as i32,
                        top as i32,
                        (((right - left) + 1.0) as i32).wrapping_add(1),
                        (((bottom - top) + 1.0) as i32).wrapping_add(1),
                    );
                    crate::grid::rect_changed(this);
                    return;
                }
            }
        }
        Organism::calculateBounds__java(this)
    }
}
