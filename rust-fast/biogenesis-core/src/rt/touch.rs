//! Contact test between two organisms, with a SIMD "fast exit".
//!
//! Java's `Organism.contact(org)` walks pairs of segments of the two organisms and only acts
//! on a pair whose lines intersect, where also this organism's segment intersects the other
//! organism's rectangle and the other's segment intersects this one's rectangle. When no
//! such pair exists it returns false without side effects. Most nearby organisms don't
//! touch, so the collision query first works out cheaply whether such a pair can exist and
//! only then runs the translated Java code (which keeps Java's order of side effects).
//!
//! What costs time in a crowd is not the arithmetic but reaching the *other* organism's
//! data, which is rarely in the CPU cache. So the test is done in two steps:
//!
//! 1. `reaches`: using only the moving organism's own segments (prepared once per query and
//!    in cache) and the other organism's rectangle (from the grid's mirror): does any segment
//!    box overlap that rectangle? If not, the other organism is never touched.
//! 2. `contact`: walk the other organism's segments against the prepared boxes, 8 at a time,
//!    and test candidates with `Line2D.linesIntersect`.
//!
//! The fast exit only ever answers "definitely no contact" by itself:
//! * A line that intersects a rectangle has a bounding box that overlaps it, and lines that
//!   intersect have overlapping boxes, except two zero-length segments (Java's
//!   `linesIntersect` is true for two points wherever they are), which are tested without
//!   the box filter.
//! * Candidates are tested with `linesIntersect` computed in 64-bit integers. With all
//!   coordinates below 2^24 in magnitude every product is below 2^50, exactly representable
//!   in a double, so Java's floating-point test and the integer test always agree. If a
//!   coordinate is outside that range the fast exit is skipped.
use crate::gen::Organism;
use crate::rt::{JRef, Rectangle};
use std::cell::UnsafeCell;

/// Per-thread buffers, reused between queries: no allocation in the collision loop.
struct Scratch {
    /// Boxes (min x, min y, max x, max y) of the moving organism's segments, in world
    /// coordinates.
    boxes: Vec<[i32; 4]>,
    /// World coordinates (x1, y1, x2, y2) of those segments.
    lines: Vec<[i32; 4]>,
    /// The segments whose box overlaps the rectangle of the organism `reach_of`.
    reach: Vec<u32>,
    reach_of: *const Organism,
    /// All coordinates are in the range where the integer line test is exact.
    in_range: bool,
    /// The query the buffers were prepared for (0: none).
    query: u64,
}

thread_local! {
    static SCRATCH: UnsafeCell<Scratch> = const {
        UnsafeCell::new(Scratch {
            boxes: Vec::new(),
            lines: Vec::new(),
            reach: Vec::new(),
            reach_of: std::ptr::null(),
            in_range: false,
            query: 0,
        })
    };
    static NEXT_QUERY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Starts a collision query of one organism: returns its number for `reaches` and `contact`.
#[inline(always)]
pub fn begin_query() -> u64 {
    let q = NEXT_QUERY.get() + 1;
    NEXT_QUERY.set(q);
    q
}

/// Largest coordinate magnitude for which the integer line test is exact.
const LIMIT: i32 = 0x00FF_FFFF;

/// `Line2D.relativeCCW` in integers.
#[inline(always)]
fn ccw(x1: i64, y1: i64, x2: i64, y2: i64, px: i64, py: i64) -> i64 {
    let (x2, y2) = (x2 - x1, y2 - y1);
    let (mut px, mut py) = (px - x1, py - y1);
    let mut c = px * y2 - py * x2;
    if c == 0 {
        c = px * x2 + py * y2;
        if c > 0 {
            px -= x2;
            py -= y2;
            c = px * x2 + py * y2;
            if c < 0 {
                c = 0;
            }
        }
    }
    c.signum()
}

/// `Line2D.linesIntersect` in integers.
#[inline(always)]
fn lines_intersect(a: [i32; 4], b: [i32; 4]) -> bool {
    let [x1, y1, x2, y2] = a.map(|v| v as i64);
    let [x3, y3, x4, y4] = b.map(|v| v as i64);
    ccw(x1, y1, x2, y2, x3, y3) * ccw(x1, y1, x2, y2, x4, y4) <= 0
        && ccw(x3, y3, x4, y4, x1, y1) * ccw(x3, y3, x4, y4, x2, y2) <= 0
}

#[inline(always)]
fn in_range(l: [i32; 4]) -> bool {
    // |v| <= LIMIT for all four, branch-free
    let m = |v: i32| (v.wrapping_add(LIMIT) as u32) <= (2 * LIMIT) as u32;
    m(l[0]) & m(l[1]) & m(l[2]) & m(l[3])
}

/// A rectangle as a box (min x, min y, max x, max y), edges included like
/// `Rectangle.outcode`.
#[inline(always)]
fn rect_box(r: Rectangle) -> [i32; 4] {
    [r.x, r.y, r.x.saturating_add(r.width), r.y.saturating_add(r.height)]
}

#[inline(always)]
fn boxes_overlap(a: &[i32; 4], b: &[i32; 4]) -> bool {
    (a[0] <= b[2]) & (b[0] <= a[2]) & (a[1] <= b[3]) & (b[1] <= a[3])
}

#[inline(always)]
fn is_point(l: &[i32; 4]) -> bool {
    (l[0] == l[2]) & (l[1] == l[3])
}

/// Fills the buffers with the moving organism's segments, once per query.
#[inline(never)]
unsafe fn prepare(s: &mut Scratch, a: &Organism, query: u64) {
    s.query = query;
    s.reach_of = std::ptr::null();
    let n = a._segments.max(0) as usize;
    s.boxes.clear();
    s.lines.clear();
    // More segments than the vector holds: let the Java code throw its exception.
    s.in_range = n <= a.__seg.len();
    if !s.in_range {
        return;
    }
    crate::prof::count(6, n as u64);
    crate::prof::count(7, 1);
    s.boxes.reserve(n);
    s.lines.reserve(n);
    let (ax, ay) = (a._centerX, a._centerY);
    let (pb, pl) = (s.boxes.as_mut_ptr(), s.lines.as_mut_ptr());
    let mut ok = true;
    for (k, g) in a.__seg.get_unchecked(..n).iter().enumerate() {
        let l = [g.x1.wrapping_add(ax), g.y1.wrapping_add(ay), g.x2.wrapping_add(ax), g.y2.wrapping_add(ay)];
        ok &= in_range(l);
        *pl.add(k) = l;
        *pb.add(k) = [l[0].min(l[2]), l[1].min(l[3]), l[0].max(l[2]), l[1].max(l[3])];
    }
    s.boxes.set_len(n);
    s.lines.set_len(n);
    s.in_range = ok;
}

/// Step 1. False only if no segment of `a` can intersect the rectangle `rb` of the organism
/// `b`, in which case `a.contact(b)` would do nothing and return false. Reads nothing of
/// `b` itself. It remembers which segments reach `rb` for step 2.
#[inline]
pub unsafe fn reaches(a: JRef<Organism>, b: JRef<Organism>, rb: Rectangle, query: u64) -> bool {
    SCRATCH.with(|s| {
        let s = &mut *s.get();
        if s.query != query {
            prepare(s, &*a.0, query);
        }
        if !s.in_range {
            return true;
        }
        let rb = rect_box(rb);
        s.reach.clear();
        s.reach_of = b.0;
        for (k, bx) in s.boxes.iter().enumerate() {
            if boxes_overlap(bx, &rb) {
                s.reach.push(k as u32);
            }
        }
        !s.reach.is_empty()
    })
}

/// Step 2. False only if no segment of `a` can intersect a segment of `b` that `contact`
/// looks at. Call it after `reaches(a, b, ..)` returned true.
#[inline]
unsafe fn may_contact(a: &Organism, b: &Organism, query: u64) -> bool {
    let nb = b._segments;
    if a._segments <= 0 || nb <= 0 {
        return false; // contact()'s loops don't run
    }
    let nb = nb as usize;
    if nb > b.__seg.len() {
        return true; // let the Java code throw its exception
    }
    SCRATCH.with(|s| {
        let s = &*s.get();
        if s.query != query || s.reach_of != b as *const Organism || !s.in_range {
            return true; // not prepared for this pair: let the Java code decide
        }
        crate::prof::count(5, nb as u64);
        let ra = rect_box(a.__super);
        let (bx, by) = (b._centerX, b._centerY);
        // This organism's rectangle relative to the other's centre, so its segments can be
        // tested as they are stored (64-bit: no overflow whatever the values).
        let (rx0, ry0) = (ra[0] as i64 - bx as i64, ra[1] as i64 - by as i64);
        let (rx1, ry1) = (ra[2] as i64 - bx as i64, ra[3] as i64 - by as i64);
        for g in b.__seg.get_unchecked(..nb) {
            // It must intersect this organism's rectangle (`intersectsLine(bline)`): most
            // segments don't, and are skipped with four comparisons.
            let (x1, y1, x2, y2) = (g.x1 as i64, g.y1 as i64, g.x2 as i64, g.y2 as i64);
            if (x1.max(x2) < rx0) | (x1.min(x2) > rx1) | (y1.max(y2) < ry0) | (y1.min(y2) > ry1) {
                continue;
            }
            // contact() only looks at segments of the other organism with modulus >= 1.
            if !(g._m >= 1.0) {
                continue;
            }
            let l = [g.x1.wrapping_add(bx), g.y1.wrapping_add(by), g.x2.wrapping_add(bx), g.y2.wrapping_add(by)];
            if !in_range(l) {
                return true;
            }
            let lbox = [l[0].min(l[2]), l[1].min(l[3]), l[0].max(l[2]), l[1].max(l[3])];
            let point = is_point(&l);
            // Only this organism's segments that reach the other's rectangle can act
            // (`org.intersectsLine(line)`).
            for &k in &s.reach {
                let al = s.lines.get_unchecked(k as usize);
                // Lines that intersect have overlapping boxes, except two points: Java's
                // linesIntersect is true for two points wherever they are.
                if (boxes_overlap(s.boxes.get_unchecked(k as usize), &lbox) || (point && is_point(al)))
                    && lines_intersect(l, *al)
                {
                    return true;
                }
            }
        }
        false
    })
}

/// `org1.contact(org2)`, for the query started with `begin_query`.
#[inline]
pub unsafe fn contact(org1: JRef<Organism>, org2: JRef<Organism>, query: u64) -> bool {
    use crate::prof;
    let t0 = prof::now();
    let maybe = may_contact(&*org1.0, &*org2.0, query);
    prof::add_time(prof::MAY_CONTACT, t0);
    if !maybe {
        return false;
    }
    prof::count(prof::MAYBE, 1);
    let t0 = prof::now();
    let r = Organism::contact(org1, org2);
    prof::add_time(prof::CONTACT, t0);
    prof::count(prof::CONTACTS, r as u64);
    r
}
