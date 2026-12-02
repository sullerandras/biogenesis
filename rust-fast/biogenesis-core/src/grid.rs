//! Broad-phase collision grid.
//!
//! A uniform grid over the world, stored as CSR arrays: `items[offsets[c]..offsets[c+1]]`
//! are the organisms whose bounding box touched cell `c` when the frame started, in the
//! world's (Java) order. It is rebuilt from scratch every frame, like Java's
//! `OrganismBuckets` (same cell size, same cell ranges, same order inside a cell), and a
//! query re-tests every candidate against its current rectangle, so the index stays valid
//! while organisms move during the frame.
//!
//! Building is O(organisms + covered cells) with sequential writes and no per-cell
//! allocations. For big worlds it runs in parallel by bands of grid rows: each band owns
//! its rows, so no two threads write the same cell and no atomics are needed.
//!
//! In parallel mode the same passes also compute what the executor needs: each organism's
//! reach (see `reach_cells`) and, per cell, the union of the cell ranges of the organisms
//! stamped in it.
use crate::gen::{Organism, Utils};

/// Upper bound used for the size of a newborn in pixels (the largest seen in long runs
/// is under 40).
const MAX_NEWBORN: f64 = 64.0;
use crate::rt::{JRef, Rectangle};
use rayon::prelude::*;

/// Size of a grid cell in pixels (Java's `OrganismBuckets` bucket size).
pub const CELL: i32 = 70;

/// Below this many organisms the count and scatter passes run on one thread.
const PARALLEL_FILL: usize = 4_096;

pub const EMPTY: [i32; 4] = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];

#[inline(always)]
pub fn union(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Cell range (min x, min y, max x, max y) of a rectangle: Java's
/// `(int)(v / (double)bucketSize)`, clamped like `OrganismBuckets` does. The range is empty
/// (min > max) for a rectangle outside the world.
#[inline(always)]
pub fn cell_range(r: Rectangle, max_w: i32, max_h: i32) -> [i32; 4] {
    // Java divides doubles and truncates: `(int)(x / 70.0)`. The values are whole numbers, so
    // a quotient that is not whole is at least 1/70 away from one, far more than a double's
    // rounding error: truncating integer division gives exactly the same cells, faster.
    let c = CELL as i64;
    let minx = ((r.x as i64 / c) as i32).max(0);
    let miny = ((r.y as i64 / c) as i32).max(0);
    let maxx = (((r.x as i64 + r.width as i64) / c) as i32).min(max_w);
    let maxy = (((r.y as i64 + r.height as i64) / c) as i32).min(max_h);
    [minx, miny, maxx, maxy]
}

/// The box, in pixels, an organism can reach this frame (min x, min y, max x, max y).
///
/// It covers the organism's body wherever it turns (a disc around its centre), one growth
/// step, how far it can move in a frame, and the places where it can put a child (a child is
/// placed next to the parent's bounding box). Anything beyond it is answered by the blocked
/// query guard of the parallel executor, so this only has to be generous, not exact.
#[inline(always)]
pub unsafe fn reach_px(o: &Organism) -> [i32; 4] {
    let r = o.__super;
    let (cx, cy) = (o._dCenterX, o._dCenterY);
    let (rx0, ry0) = (r.x as f64, r.y as f64);
    let (rx1, ry1) = (rx0 + r.width as f64, ry0 + r.height as f64);
    let ex = (cx - rx0).max(rx1 - cx).max(0.0);
    let ey = (cy - ry0).max(ry1 - cy).max(0.0);
    let rho = (ex * ex + ey * ey).sqrt();
    let size = r.width.max(r.height) as f64;
    // How far it can move: its speed is at most 5 after a collision, and a few reactions
    // multiply it by up to 3.
    let mv = (3.0 * o.dx.abs().max(o.dy.abs()) + 1.0).max(6.0);
    // Its body wherever it turns, after one growth step.
    let body = rho * 1.15 + 2.0;
    // A child is put next to the parent's rectangle, so the reach is half the parent plus
    // the child. A newborn is the adult shape at the smallest growth scale: about 0.18 of
    // the parent's own adult size, with room for mutations. With another genetic code to
    // reproduce (an infection) the child can be any newborn.
    // (twice `rho` is at least its length whichever way it is turned; a newborn is turned
    // another way)
    let grown = 2.0 * rho / Utils::scale[(o._growthRatio.clamp(1, 16) - 1) as usize];
    let child = if o._infectedGeneticCode.is_null() && o._savedGeneticCode.is_null() {
        (grown * 0.27 + 8.0).min(MAX_NEWBORN)
    } else {
        MAX_NEWBORN
    };
    let place = size * 0.575 + child + 2.0;
    let h = body.max(place) + mv;
    [
        (cx - h).min(rx0).floor() as i32,
        (cy - h).min(ry0).floor() as i32,
        (cx + h).max(rx1).ceil() as i32,
        (cy + h).max(ry1).ceil() as i32,
    ]
}

/// The grid cells a pixel box covers (min x, min y, max x, max y; never empty: a box
/// outside the world gets the nearest border cells).
#[inline(always)]
pub fn cells_of(b: [i32; 4], max_w: i32, max_h: i32) -> [i32; 4] {
    let x0 = b[0].div_euclid(CELL).clamp(0, max_w);
    let y0 = b[1].div_euclid(CELL).clamp(0, max_h);
    [x0, y0, b[2].div_euclid(CELL).clamp(x0, max_w), b[3].div_euclid(CELL).clamp(y0, max_h)]
}

/// A rectangle of the mirror. Tasks that run at the same time may read a rectangle another
/// task is changing (only ever one that can't intersect their own boxes, see `rect_changed`),
/// so the fields are atomics; on x86 they compile to plain loads and stores.
#[repr(C)]
pub struct MirrorRect([std::sync::atomic::AtomicI32; 4]);
impl MirrorRect {
    pub fn new() -> MirrorRect {
        MirrorRect([const { std::sync::atomic::AtomicI32::new(0) }; 4])
    }
    #[inline(always)]
    pub fn load(&self) -> Rectangle {
        use std::sync::atomic::Ordering::Relaxed;
        Rectangle {
            x: self.0[0].load(Relaxed),
            y: self.0[1].load(Relaxed),
            width: self.0[2].load(Relaxed),
            height: self.0[3].load(Relaxed),
        }
    }
    #[inline(always)]
    pub fn store(&self, r: Rectangle) {
        use std::sync::atomic::Ordering::Relaxed;
        self.0[0].store(r.x, Relaxed);
        self.0[1].store(r.y, Relaxed);
        self.0[2].store(r.width, Relaxed);
        self.0[3].store(r.height, Relaxed);
    }
}

/// Nanoseconds spent in the phases of the parallel build (read organisms, bands, count,
/// prefix sums, scatter), for the profile output.
pub static BUILD_NANOS: [std::sync::atomic::AtomicU64; 7] = [const { std::sync::atomic::AtomicU64::new(0) }; 7];

/// The rectangle mirror of the grid in use (pointer and length).
static mut MIRROR: (*const MirrorRect, usize) = (std::ptr::null(), 0);

/// Must be called after an organism's rectangle changes: copies it to the mirror.
/// (Organisms that are not in this frame's grid, such as newborns, have no slot.)
#[inline(always)]
pub unsafe fn rect_changed(o: JRef<Organism>) {
    let i = (*o.0).__idx as usize;
    let (p, n) = MIRROR;
    if i < n {
        let r = (*o.0).__super;
        let c = crate::world::ctx();
        if !c.is_null() {
            // In a task, a rectangle is only published while it is inside the task's box:
            // then every value another task can read of it is inside that box, which the
            // other task's own box doesn't touch. (A rectangle outside the box belongs to a
            // move that the blocked query guard then undoes.)
            let b = &(*c).cells;
            let inside = (r.x >= b[0])
                & (r.y >= b[1])
                & (r.x as i64 + r.width as i64 <= b[2] as i64)
                & (r.y as i64 + r.height as i64 <= b[3] as i64);
            if !inside {
                (*c).unpublished += 1;
                return;
            }
        }
        (*p.add(i)).store(r);
    }
}

impl Drop for Grid {
    fn drop(&mut self) {
        unsafe {
            if MIRROR.0 == self.rects.as_ptr() {
                MIRROR = (std::ptr::null(), 0);
            }
        }
    }
}

struct SyncPtr<T>(*mut T);
unsafe impl<T> Sync for SyncPtr<T> {}
unsafe impl<T> Send for SyncPtr<T> {}

pub struct Grid {
    /// Largest cell index in x and y (the grid has `(max_w + 1) * (max_h + 1)` cells).
    pub max_w: i32,
    pub max_h: i32,
    pub stride: usize,
    pub offsets: Vec<u32>,
    /// Indices into `orgs` (and `rects`).
    pub items: Vec<u32>,
    /// The frame's organisms, in world order.
    pub orgs: Vec<JRef<Organism>>,
    /// Mirror of every organism's current rectangle, kept up to date while organisms move
    /// (see `rect_changed`). A query tests candidates against this dense array instead of
    /// reading each candidate's own (large, scattered) object: most candidates fail the
    /// rectangle test, so most never need to be touched at all.
    pub rects: Vec<MirrorRect>,
    /// Cell range of each organism, in world order.
    pub ranges: Vec<[i32; 4]>,
    /// Parallel mode only: reach of each organism, in world order.
    pub reach: Vec<[i32; 4]>,
    /// Parallel mode only: per cell, the union of the reaches of the organisms stamped in it
    /// (an organism can make one it touches reproduce, so a task must cover the reach of
    /// its organisms' neighbours too).
    pub cell_union: Vec<[i32; 4]>,
    band_off: Vec<u32>,
    band_items: Vec<u32>,
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Grid {
        let max_w = (width + CELL - 1) / CELL;
        let max_h = (height + CELL - 1) / CELL;
        let stride = (max_w + 1) as usize;
        Grid {
            max_w,
            max_h,
            stride,
            offsets: vec![0; stride * (max_h + 1) as usize + 1],
            items: Vec::new(),
            orgs: Vec::new(),
            rects: Vec::new(),
            ranges: Vec::new(),
            reach: Vec::new(),
            cell_union: Vec::new(),
            band_off: Vec::new(),
            band_items: Vec::new(),
        }
    }

    #[inline(always)]
    pub fn ncells(&self) -> usize {
        self.stride * (self.max_h + 1) as usize
    }

    /// Rebuilds the grid from the organisms (in world order). With a thread pool (parallel
    /// mode) it also fills `reach` and `cell_union`.
    pub unsafe fn build(&mut self, orgs: &[JRef<Organism>], pool: Option<&rayon::ThreadPool>) {
        let t_setup = std::time::Instant::now();
        let n = orgs.len();
        self.orgs.clear();
        self.orgs.extend_from_slice(orgs);
        self.rects.clear();
        self.rects.resize_with(n, MirrorRect::new);
        MIRROR = (self.rects.as_ptr(), n);
        let (max_w, max_h, stride) = (self.max_w, self.max_h, self.stride);
        let ncells = self.ncells();
        let extras = pool.is_some();
        self.ranges.clear();
        self.ranges.resize(n, [0; 4]);
        self.reach.clear();
        if extras {
            self.reach.resize(n, [0; 4]);
            self.cell_union.clear();
            self.cell_union.resize(ncells, EMPTY);
        }
        let pool = match pool {
            Some(p) if n >= 4096 => p,
            _ => {
                self.build_serial(orgs, extras);
                return;
            }
        };

        BUILD_NANOS[6].fetch_add(t_setup.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        let mut lap = std::time::Instant::now();
        let mut mark = |k: usize| {
            let now = std::time::Instant::now();
            BUILD_NANOS[k].fetch_add((now - lap).as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
            lap = now;
        };
        // Pass 0 (parallel): read every organism once: cell range and reach.
        {
            let (ranges, reach) = (&mut self.ranges, &mut self.reach);
            pool.install(|| {
                let rects = &self.rects;
                ranges.par_chunks_mut(1024).zip(reach.par_chunks_mut(1024)).zip(rects.par_chunks(1024)).zip(orgs.par_chunks(1024)).enumerate().for_each(
                    |(chunk, (((rs, es), ms), os))| {
                        for k in 0..os.len() {
                            let o = &mut *os[k].0;
                            o.__idx = (chunk * 1024 + k) as u32;
                            ms[k].store(o.__super);
                            rs[k] = cell_range(o.__super, max_w, max_h);
                            es[k] = reach_px(o);
                        }
                    },
                );
            });
        }

        mark(0);
        if n < PARALLEL_FILL {
            // The rest is a few tens of microseconds of sequential work at this size:
            // less than the cost of starting more parallel passes.
            self.fill_serial(orgs, extras);
            mark(4);
            return;
        }
        // Bands of rows (a power of two rows each, so a row's band is a shift), and the
        // organisms crossing each band in world order (a stable counting sort, serial: it
        // only walks the ranges array).
        let rows = (max_h + 1) as usize;
        let want = (pool.current_num_threads() * 4).clamp(1, rows);
        let band_rows = (rows / want).max(1).next_power_of_two();
        let bands = rows.div_ceil(band_rows);
        let br = band_rows.trailing_zeros();
        self.band_off.clear();
        self.band_off.resize(bands + 1, 0);
        for r in &self.ranges {
            if r[0] <= r[2] && r[1] <= r[3] {
                for b in r[1] >> br..=r[3] >> br {
                    self.band_off[b as usize + 1] += 1;
                }
            }
        }
        let mut sum = 0u32;
        for c in self.band_off.iter_mut().skip(1) {
            let cnt = *c;
            *c = sum;
            sum += cnt;
        }
        self.band_items.clear();
        self.band_items.resize(sum as usize, 0);
        for (i, r) in self.ranges.iter().enumerate() {
            if r[0] <= r[2] && r[1] <= r[3] {
                for b in r[1] >> br..=r[3] >> br {
                    let slot = &mut self.band_off[b as usize + 1];
                    self.band_items[*slot as usize] = i as u32;
                    *slot += 1;
                }
            }
        }
        let ranges = &self.ranges;
        let reach = &self.reach;
        let (band_off, band_items) = (&self.band_off, &self.band_items);
        let members = |b: usize| &band_items[band_off[b] as usize..band_off[b + 1] as usize];

        mark(1);
        // Pass 1 (parallel by band): counts, each band into its own rows of `offsets[1..]`.
        self.offsets.iter_mut().for_each(|c| *c = 0);
        {
            let counts = &mut self.offsets[1..];
            pool.install(|| {
                counts.par_chunks_mut(band_rows * stride).enumerate().for_each(|(b, rowsl)| {
                    let y0 = (b * band_rows) as i32;
                    let y1 = y0 + (rowsl.len() / stride) as i32 - 1;
                    for &i in members(b) {
                        let r = ranges[i as usize];
                        for y in r[1].max(y0)..=r[3].min(y1) {
                            let row = (y - y0) as usize * stride;
                            for c in &mut rowsl[row + r[0] as usize..=row + r[2] as usize] {
                                *c += 1;
                            }
                        }
                    }
                });
            });
        }
        mark(2);
        // Prefix sums: offsets[c + 1] = start of cell c (the scatter cursor).
        let mut sum = 0u32;
        for c in self.offsets.iter_mut().skip(1) {
            let cnt = *c;
            *c = sum;
            sum += cnt;
        }
        self.items.clear();
        self.items.resize(sum as usize, 0);

        mark(3);
        // Pass 2 (parallel by band): scatter. A band's cells are a contiguous part of
        // `items`, so bands write disjoint parts of it. The cell unions are folded in.
        {
            let items = SyncPtr(self.items.as_mut_ptr());
            let cursors = &mut self.offsets[1..];
            let cell_union = &mut self.cell_union;
            pool.install(|| {
                cursors
                    .par_chunks_mut(band_rows * stride)
                    .zip(cell_union.par_chunks_mut(band_rows * stride))
                    .enumerate()
                    .for_each(|(b, (rowsl, unions))| {
                        let items = &items;
                        let y0 = (b * band_rows) as i32;
                        let y1 = y0 + (rowsl.len() / stride) as i32 - 1;
                        for &i in members(b) {
                            let r = ranges[i as usize];
                            for y in r[1].max(y0)..=r[3].min(y1) {
                                let row = (y - y0) as usize * stride;
                                for x in row + r[0] as usize..=row + r[2] as usize {
                                    let c = &mut rowsl[x];
                                    *items.0.add(*c as usize) = i;
                                    *c += 1;
                                    unions[x] = union(unions[x], reach[i as usize]);
                                }
                            }
                        }
                    });
            });
        }
        mark(4);
        debug_assert_eq!(self.offsets[ncells], sum);
    }

    unsafe fn build_serial(&mut self, orgs: &[JRef<Organism>], extras: bool) {
        let (max_w, max_h) = (self.max_w, self.max_h);
        for (k, o) in orgs.iter().enumerate() {
            let o = &mut *o.0;
            o.__idx = k as u32;
            self.rects[k].store(o.__super);
            self.ranges[k] = cell_range(o.__super, max_w, max_h);
            if extras {
                self.reach[k] = reach_px(o);
            }
        }
        self.fill_serial(orgs, extras);
    }

    /// Count, prefix sums and scatter from `ranges`, on one thread.
    unsafe fn fill_serial(&mut self, _orgs: &[JRef<Organism>], extras: bool) {
        let stride = self.stride;
        // Pass 1: count.
        let counts = &mut self.offsets;
        counts.iter_mut().for_each(|c| *c = 0);
        for r in &self.ranges {
            for y in r[1]..=r[3] {
                let row = y as usize * stride;
                for x in r[0]..=r[2] {
                    counts[row + x as usize + 1] += 1;
                }
            }
        }
        // Prefix sums: offsets[c + 1] = start of cell c (the scatter cursor).
        let mut sum = 0u32;
        for c in counts.iter_mut().skip(1) {
            let n = *c;
            *c = sum;
            sum += n;
        }
        // Pass 2: scatter, advancing the cursors: offsets[c + 1] ends as the end of cell c.
        self.items.clear();
        self.items.resize(sum as usize, 0);
        for (o, r) in self.ranges.iter().enumerate() {
            for y in r[1]..=r[3] {
                let row = y as usize * stride;
                for x in r[0]..=r[2] {
                    let slot = &mut self.offsets[row + x as usize + 1];
                    self.items[*slot as usize] = o as u32;
                    *slot += 1;
                    if extras {
                        let u = &mut self.cell_union[row + x as usize];
                        *u = union(*u, self.reach[o]);
                    }
                }
            }
        }
    }

    /// The organisms stamped in cell (x, y).
    #[inline(always)]
    pub fn cell(&self, x: i32, y: i32) -> &[u32] {
        let c = y as usize * self.stride + x as usize;
        unsafe {
            let a = *self.offsets.get_unchecked(c) as usize;
            let b = *self.offsets.get_unchecked(c + 1) as usize;
            self.items.get_unchecked(a..b)
        }
    }
}
