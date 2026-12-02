//! Deterministic parallel executor.
//!
//! With more than one thread, a frame moves organisms that are far from each other at the
//! same time. The result depends on the seed only, never on the number of threads or on
//! scheduling (it is not Java's result: every task draws from its own random stream).
//!
//! One frame:
//!  0. Frame seed: the world's generator is stepped twice, whatever the thread count.
//!  1. Every organism gets a conservative *influence box* (in grid cells): where it can be
//!     or place a child this frame, plus the whole extent of every organism it could touch.
//!  2. Organisms are bucketed (stable counting sort, so in Java order) into *blocks* of
//!     G x G grid cells. A block's box is the union of its members' influence boxes.
//!  3. Two blocks whose boxes share a cell *conflict*: they may touch the same organism.
//!  4. Blocks get a class (2 x 2 checkerboard) and, greedily, a colour that differs from
//!     earlier conflicting blocks of the same class. Tasks are ordered by
//!     (class, colour, block index); every conflict edge points from the earlier task to
//!     the later one, which gives a dependency DAG with short chains.
//!  5. The DAG runs on rayon: a task starts as soon as its predecessors are done, and it
//!     works on a private context (atmosphere copy with a quota, random generator, grid
//!     window, lists of births and deaths), so tasks that run at the same time share nothing.
//!  6. The contexts are merged into the world serially, in task order.
//!
//! A task may only query the collision grid inside its block's box; a query that leaves it
//! is answered with "something is there" and counted (`blocked`), so an influence box that
//! is too small can make an organism behave as if it was blocked but never lets two threads
//! touch the same organism. Because every input of a frame (block layout, conflict graph,
//! task order, seeds, quotas) is fixed before any thread starts and none depends on the
//! thread count, more threads only change when independent tasks run, never what they compute.
use crate::gen::Organism;
use crate::rt::random::{splitmix64, WORLD_RNG};
use crate::rt::{JRef, JavaRandom};
use crate::grid::{cells_of, union, Grid, CELL, EMPTY};
use crate::world::{set_ctx, TaskCtx, World, NGAS};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

/// Stack size of the simulation threads: the translated Java methods are huge functions
/// with large frames, and they nest.
pub const STACK_SIZE: usize = 64 << 20;

#[inline(always)]
fn overlap(a: &[i32; 4], b: &[i32; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

struct SyncPtr<T>(*mut T);
unsafe impl<T> Sync for SyncPtr<T> {}
unsafe impl<T> Send for SyncPtr<T> {}
impl<T> Clone for SyncPtr<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SyncPtr<T> {}

/// Totals since the executor was created.
#[derive(Clone, Debug, Default)]
pub struct ExecStats {
    pub frames: u64,
    pub tasks: u64,
    pub largest_task: u32,
    pub organisms: u64,
    /// Grid queries that left their task's box (answered conservatively).
    pub blocked: u64,
    pub edges: u64,
    pub plan_nanos: u64,
    /// Part of the planning time spent on the influence boxes (the parallel part).
    pub boxes_nanos: u64,
    /// Time to rebuild the collision grid (outside the executor, all modes).
    pub grid_nanos: u64,
    /// Whole frames (all modes).
    pub frame_nanos: u64,
    pub all_frames: u64,
    pub run_nanos: u64,
    pub merge_nanos: u64,
    /// Sum of all task times.
    pub work_nanos: u64,
    /// Sum over frames of the longest dependency chain (critical path) in task time.
    pub span_nanos: u64,
    pub max_colours: u32,
    /// Sum over frames of the number of tasks on the critical path, and of the longest task.
    pub span_tasks: u64,
    pub longest_task_nanos: u64,
    /// Sums of box widths in cells (own range, reach, influence, task box), for the profile.
    pub widths: [u64; 4],
}

pub struct Executor {
    threads: usize,
    pool: Option<rayon::ThreadPool>,
    pool_threads: usize,
    /// Block size G in grid cells.
    pub block: i32,
    pub stats: ExecStats,
    /// Planning time by step (cut, bucket, lattice, edges, colour, order, DAG, contexts).
    pub laps: [u64; 10],
    // Buffers reused every frame.
    lat_of: Vec<u16>,
    home: Vec<u32>,
    block_off: Vec<u32>,
    block_items: Vec<u32>,
    block_box: Vec<[i32; 4]>,
    cell_count: Vec<u32>,
    cell_leaf: Vec<u32>,
    leaf_key: Vec<u64>,
    /// A block with more organisms than this is cut into four.
    pub split: u32,
    task_block: Vec<u32>,
    lat_off: Vec<u32>,
    lat_items: Vec<u32>,
    edges: Vec<(u32, u32)>,
    adj_off: Vec<u32>,
    adj: Vec<u32>,
    colour: Vec<u32>,
    order: Vec<u32>,
    rank: Vec<u32>,
    succ_off: Vec<u32>,
    succ: Vec<u32>,
    indeg: Vec<AtomicU32>,
    ctxs: Vec<TaskCtx>,
    start: Vec<u64>,
    depth: Vec<u32>,
    sweep: Vec<u32>,
    sweep_pos: Vec<u32>,
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

/// Number of physical cores (two hardware threads of one core compete for the same
/// execution units, so one simulation thread per core gives nearly all the throughput).
pub fn default_threads() -> usize {
    if let Ok(v) = std::env::var("RAYON_NUM_THREADS") {
        if let Ok(n) = v.parse::<usize>() {
            if n > 0 {
                return n;
            }
        }
    }
    num_cpus::get_physical().max(1)
}

impl Executor {
    pub fn new() -> Executor {
        let block = std::env::var("BIOGENESIS_BLOCK").ok().and_then(|v| v.parse().ok()).unwrap_or(8).max(1);
        Executor {
            threads: 1,
            pool: None,
            pool_threads: 0,
            block,
            stats: ExecStats::default(),
            laps: [0; 10],
            lat_of: Vec::new(),
            home: Vec::new(),
            block_off: Vec::new(),
            block_items: Vec::new(),
            block_box: Vec::new(),
            cell_count: Vec::new(),
            cell_leaf: Vec::new(),
            leaf_key: Vec::new(),
            split: std::env::var("BIOGENESIS_SPLIT").ok().and_then(|v| v.parse().ok()).unwrap_or(96),
            task_block: Vec::new(),
            lat_off: Vec::new(),
            lat_items: Vec::new(),
            edges: Vec::new(),
            adj_off: Vec::new(),
            adj: Vec::new(),
            colour: Vec::new(),
            order: Vec::new(),
            rank: Vec::new(),
            succ_off: Vec::new(),
            succ: Vec::new(),
            indeg: Vec::new(),
            ctxs: Vec::new(),
            start: Vec::new(),
            depth: Vec::new(),
            sweep: Vec::new(),
            sweep_pos: Vec::new(),
        }
    }
    /// 1 = exact mode (Java's order and results); more = deterministic parallel mode.
    pub fn threads(&self) -> usize {
        self.threads
    }
    /// 0 = one thread per physical core.
    pub fn set_threads(&mut self, n: usize) {
        self.threads = if n == 0 { default_threads() } else { n };
    }
    pub fn pool(&self) -> Option<&rayon::ThreadPool> {
        self.pool.as_ref()
    }
    pub fn ensure_pool(&mut self) {
        if self.pool.is_none() || self.pool_threads != self.threads {
            self.pool = Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(self.threads)
                    .thread_name(|i| format!("biogenesis-sim-{i}"))
                    .stack_size(STACK_SIZE)
                    .build()
                    .expect("start simulation threads"),
            );
            self.pool_threads = self.threads;
        }
    }
    pub fn profile(&self) -> String {
        let s = &self.stats;
        let all = format!(
            "frames: {:.3} ms each, of which grid build {:.3} ms
",
            s.frame_nanos as f64 / s.all_frames.max(1) as f64 / 1e6,
            s.grid_nanos as f64 / s.all_frames.max(1) as f64 / 1e6
        );
        if s.frames == 0 {
            return all;
        }
        let gb: Vec<String> = crate::grid::BUILD_NANOS
            .iter()
            .map(|a| format!("{:.3}", a.load(Ordering::Relaxed) as f64 / s.frames as f64 / 1e6))
            .collect();
        let all = all + &format!("grid build phases (read, bands, count, prefix, scatter, list, setup): {} ms
", gb.join(", "));
        let f = s.frames as f64;
        let laps: Vec<String> = self.laps[..8].iter().map(|v| format!("{:.3}", *v as f64 / s.frames as f64 / 1e6)).collect();
        let all = all + &format!("plan steps (cut, bucket, lattice, edges, colour, order, DAG, contexts): {} ms
", laps.join(", "));
        let all = if cfg!(feature = "prof") {
            let o = s.organisms.max(1) as f64;
            all + &format!(
                "average widths in cells: organism {:.2}, reach {:.2}, influence {:.2}, task box {:.2}
",
                s.widths[0] as f64 / o,
                s.widths[1] as f64 / o,
                s.widths[2] as f64 / o,
                s.widths[3] as f64 / s.tasks.max(1) as f64
            )
        } else {
            all
        };
        all + &format!(
            "executor: {} frames, block {} cells, {:.1} tasks/frame ({:.1} organisms each, largest {}), \
             {:.1} conflict edges/frame, max {} colours, blocked queries {}\n\
             per frame: plan {:.3} ms (boxes {:.3} ms), run {:.3} ms, merge {:.3} ms; work {:.3} ms, critical path {:.3} ms of {:.1} tasks (longest task {:.3} ms) \
             (parallelism available {:.1}x, achieved {:.1}x)\n",
            s.frames,
            self.block,
            s.tasks as f64 / f,
            s.organisms as f64 / s.tasks.max(1) as f64,
            s.largest_task,
            s.edges as f64 / f,
            s.max_colours,
            s.blocked,
            s.plan_nanos as f64 / f / 1e6,
            s.boxes_nanos as f64 / f / 1e6,
            s.run_nanos as f64 / f / 1e6,
            s.merge_nanos as f64 / f / 1e6,
            s.work_nanos as f64 / f / 1e6,
            s.span_nanos as f64 / f / 1e6,
            s.span_tasks as f64 / f,
            s.longest_task_nanos as f64 / f / 1e6,
            s.work_nanos as f64 / s.span_nanos.max(1) as f64,
            s.work_nanos as f64 / s.run_nanos.max(1) as f64,
        )
    }
}

/// Moves all organisms of `list` (the world's organisms in Java order) for one frame.
pub unsafe fn run_frame(w: JRef<World>, list: &[JRef<Organism>]) {
    let wd = &mut *w.0;
    let ex = &mut *(&mut wd.executor as *mut Executor);
    let grid: &Grid = &*(&wd.grid as *const Grid);
    let pool = ex.pool.as_ref().expect("thread pool");
    let t_plan = Instant::now();

    // 0. Frame seed: the same two steps of the world's generator for any thread count.
    let hi = WORLD_RNG.next(32) as u32 as u64;
    let lo = WORLD_RNG.next(32) as u32 as u64;
    let frame_seed = (hi << 32) | lo;

    let n = list.len();
    let (max_w, max_h, stride) = (grid.max_w, grid.max_h, grid.stride);
    let g = ex.block;
    let lw = (max_w / g + 1) as usize;
    let lh = (max_h / g + 1) as usize;
    let nblocks = lw * lh;

    // 1. Home cell of every organism: the first cell of its range (replaced by its block
    //    below).
    ex.home.clear();
    ex.home.resize(n, 0);
    // Cell coordinate -> lattice (block) coordinate, as a table instead of a division.
    ex.lat_of.clear();
    ex.lat_of.extend((0..=max_w.max(max_h)).map(|c| (c / g) as u16));
    let lat_of = &ex.lat_of;
    for k in 0..n {
        let range = grid.ranges[k];
        ex.home[k] = (range[1].clamp(0, max_h) as usize * stride + range[0].clamp(0, max_w) as usize) as u32;
    }
    let boxes_nanos = t_plan.elapsed().as_nanos() as u64;
    let mut lap_t = Instant::now();
    let mut lap_k = 0usize;
    let mut lap = |ex_laps: &mut [u64; 10]| {
        let now = Instant::now();
        ex_laps[lap_k] += (now - lap_t).as_nanos() as u64;
        lap_t = now;
        lap_k += 1;
    };
    if cfg!(feature = "prof") {
        for k in 0..n {
            let w = |b: [i32; 4]| (b[2] - b[0] + 1).max(0) as u64;
            ex.stats.widths[0] += w(grid.ranges[k]) * 70;
            ex.stats.widths[1] += w(grid.reach[k]);
        }
    }

    // 2a. Blocks. The world is cut into squares of G x G cells; a square holding more than
    //     `split` organisms is cut into four, again and again down to single cells. So a
    //     crowd becomes many small tasks instead of one long one, and the open water stays
    //     a few big ones. (The cut only depends on where the organisms are.)
    let ncells = stride * (max_h + 1) as usize;
    ex.cell_count.clear();
    ex.cell_count.resize(ncells, 0);
    for k in 0..n {
        ex.cell_count[ex.home[k] as usize] += 1;
    }
    ex.cell_leaf.clear();
    ex.cell_leaf.resize(ncells, u32::MAX);
    ex.leaf_key.clear();
    {
        struct Cut<'a> {
            count: &'a [u32],
            leaf: &'a mut [u32],
            keys: &'a mut Vec<u64>,
            stride: usize,
            split: u32,
        }
        impl Cut<'_> {
            fn cut(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
                // cells [x0, x1) x [y0, y1)
                let mut total = 0u32;
                for y in y0..y1 {
                    let row = y as usize * self.stride;
                    for c in &self.count[row + x0 as usize..row + x1 as usize] {
                        total += *c;
                    }
                }
                if total == 0 {
                    return;
                }
                let (w, h) = (x1 - x0, y1 - y0);
                if total > self.split && (w > 1 || h > 1) {
                    let (mx, my) = (x0 + (w + 1) / 2, y0 + (h + 1) / 2);
                    self.cut(x0, y0, mx, my);
                    if mx < x1 {
                        self.cut(mx, y0, x1, my);
                    }
                    if my < y1 {
                        self.cut(x0, my, mx, y1);
                        if mx < x1 {
                            self.cut(mx, my, x1, y1);
                        }
                    }
                    return;
                }
                let id = self.keys.len() as u32;
                self.keys.push(((x0 as u64) << 40) | ((y0 as u64) << 16) | (w.max(h) as u64));
                for y in y0..y1 {
                    let row = y as usize * self.stride;
                    for l in &mut self.leaf[row + x0 as usize..row + x1 as usize] {
                        *l = id;
                    }
                }
            }
        }
        let mut cut = Cut {
            count: &ex.cell_count,
            leaf: &mut ex.cell_leaf,
            keys: &mut ex.leaf_key,
            stride,
            split: ex.split,
        };
        let mut y = 0;
        while y <= max_h {
            let mut x = 0;
            while x <= max_w {
                cut.cut(x, y, (x + g).min(max_w + 1), (y + g).min(max_h + 1));
                x += g;
            }
            y += g;
        }
    }
    let nleaves = ex.leaf_key.len();
    for k in 0..n {
        ex.home[k] = ex.cell_leaf[ex.home[k] as usize];
    }

    lap(&mut ex.laps);
    // 2b. Bucket organisms into blocks (stable counting sort: Java order inside a block),
    //     and 3. block boxes.
    ex.block_off.clear();
    ex.block_off.resize(nleaves + 1, 0);
    ex.block_box.clear();
    ex.block_box.resize(nleaves, EMPTY);
    for k in 0..n {
        let b = ex.home[k] as usize;
        ex.block_off[b + 1] += 1;
        ex.block_box[b] = union(ex.block_box[b], grid.reach[k]);
    }
    // A block's box, in pixels: where its organisms can reach, and where every organism
    // listed in the cells under that can reach (the ones a query can find, which a touch
    // can then make reproduce). The grid build left the per-cell unions of reaches.
    for b in 0..nleaves {
        let hull = ex.block_box[b];
        let rc = cells_of(hull, max_w, max_h);
        let mut acc = hull;
        for y in rc[1]..=rc[3] {
            let row = y as usize * stride;
            for u in &grid.cell_union[row + rc[0] as usize..=row + rc[2] as usize] {
                acc = union(acc, *u);
            }
        }
        ex.block_box[b] = acc;
    }
    let mut sum = 0u32;
    for c in ex.block_off.iter_mut().skip(1) {
        let cnt = *c;
        *c = sum;
        sum += cnt;
    }
    ex.block_items.clear();
    ex.block_items.resize(n, 0);
    for k in 0..n {
        let slot = &mut ex.block_off[ex.home[k] as usize + 1];
        ex.block_items[*slot as usize] = k as u32;
        *slot += 1;
    }
    // Tasks: the blocks (none is empty), in the order they were cut.
    ex.task_block.clear();
    ex.task_block.extend(0..nleaves as u32);
    let nt = nleaves;

    lap(&mut ex.laps);
    // 4. Lattice cell -> tasks whose box covers it (counting sort into CSR).
    let lat = |bx: &[i32; 4]| cells_of(*bx, max_w, max_h).map(|c| lat_of[c as usize] as i32);
    ex.lat_off.clear();
    ex.lat_off.resize(nblocks + 1, 0);
    for t in 0..nt {
        let l = lat(&ex.block_box[ex.task_block[t] as usize]);
        for y in l[1]..=l[3] {
            for x in l[0]..=l[2] {
                ex.lat_off[y as usize * lw + x as usize + 1] += 1;
            }
        }
    }
    let mut sum = 0u32;
    for c in ex.lat_off.iter_mut().skip(1) {
        let cnt = *c;
        *c = sum;
        sum += cnt;
    }
    ex.lat_items.clear();
    ex.lat_items.resize(sum as usize, 0);
    for t in 0..nt {
        let l = lat(&ex.block_box[ex.task_block[t] as usize]);
        for y in l[1]..=l[3] {
            for x in l[0]..=l[2] {
                let slot = &mut ex.lat_off[y as usize * lw + x as usize + 1];
                ex.lat_items[*slot as usize] = t as u32;
                *slot += 1;
            }
        }
    }

    lap(&mut ex.laps);
    // 5. Conflict edges: pairs of tasks whose boxes share a grid cell. A pair is reported
    //    only in the lattice cell holding the top-left corner of the boxes' common lattice
    //    range, so no pair is found twice.
    ex.edges.clear();
    {
        let (lat_off, lat_items, block_box, task_block) = (&ex.lat_off, &ex.lat_items, &ex.block_box, &ex.task_block);
        let cell_pairs = |lc: usize, out: &mut Vec<(u32, u32)>| {
            let (a, b) = (lat_off[lc] as usize, lat_off[lc + 1] as usize);
            if b - a < 2 {
                return;
            }
            let (lx, ly) = ((lc % lw) as i32, (lc / lw) as i32);
            for p in a..b {
                let tp = lat_items[p];
                let bp = &block_box[task_block[tp as usize] as usize];
                for q in p + 1..b {
                    let tq = lat_items[q];
                    let bq = &block_box[task_block[tq as usize] as usize];
                    if overlap(bp, bq)
                        && lat_of[bp[0].max(bq[0]).div_euclid(CELL).clamp(0, max_w) as usize] as i32 == lx
                        && lat_of[bp[1].max(bq[1]).div_euclid(CELL).clamp(0, max_h) as usize] as i32 == ly
                    {
                        out.push((tp.min(tq), tp.max(tq)));
                    }
                }
            }
        };
        if nt >= 256 {
            // Each lattice cell is independent: the cells are searched in parallel and the
            // pairs joined in cell order.
            let chunk = (nblocks / (pool.current_num_threads() * 4)).max(1);
            let parts: Vec<Vec<(u32, u32)>> = pool.install(|| {
                (0..nblocks.div_ceil(chunk))
                    .into_par_iter()
                    .map(|c| {
                        let mut out = Vec::new();
                        for lc in c * chunk..((c + 1) * chunk).min(nblocks) {
                            cell_pairs(lc, &mut out);
                        }
                        out
                    })
                    .collect()
            });
            for part in parts {
                ex.edges.extend_from_slice(&part);
            }
        } else {
            for lc in 0..nblocks {
                cell_pairs(lc, &mut ex.edges);
            }
        }
    }

    lap(&mut ex.laps);
    // 6. Greedy colouring, in task order: the smallest colour no earlier conflicting task
    //    has. Tasks of one colour never conflict, so the longest chain of dependent tasks
    //    is at most the number of colours.
    ex.adj_off.clear();
    ex.adj_off.resize(nt + 1, 0);
    for &(u, v) in &ex.edges {
        ex.adj_off[u as usize + 1] += 1;
        ex.adj_off[v as usize + 1] += 1;
    }
    let mut sum = 0u32;
    for c in ex.adj_off.iter_mut().skip(1) {
        let cnt = *c;
        *c = sum;
        sum += cnt;
    }
    ex.adj.clear();
    ex.adj.resize(sum as usize, 0);
    for &(u, v) in &ex.edges {
        let s = &mut ex.adj_off[u as usize + 1];
        ex.adj[*s as usize] = v;
        *s += 1;
        let s = &mut ex.adj_off[v as usize + 1];
        ex.adj[*s as usize] = u;
        *s += 1;
    }
    //    The tasks are taken row by row (by the top-left cell of their block): on a
    //    lattice of equal blocks that sweep yields the periodic pattern with the fewest
    //    colours, where the order the blocks were cut in needs about twice as many.
    ex.sweep.clear();
    ex.sweep.extend(0..nt as u32);
    {
        let keys = &ex.leaf_key;
        // key = x0 << 40 | y0 << 16 | size
        ex.sweep.sort_unstable_by_key(|&t| {
            let k = keys[t as usize];
            (((k >> 16) & 0xFF_FFFF) << 24) | (k >> 40)
        });
    }
    ex.sweep_pos.clear();
    ex.sweep_pos.resize(nt, 0);
    for (i, &t) in ex.sweep.iter().enumerate() {
        ex.sweep_pos[t as usize] = i as u32;
    }
    ex.colour.clear();
    ex.colour.resize(nt, 0);
    let mut max_colour = 0u32;
    for i in 0..nt {
        let t = ex.sweep[i] as usize;
        let mut used = 0u64;
        for &u in &ex.adj[ex.adj_off[t] as usize..ex.adj_off[t + 1] as usize] {
            if (ex.sweep_pos[u as usize] as usize) < i {
                used |= 1u64 << ex.colour[u as usize].min(63);
            }
        }
        let c = (!used).trailing_zeros().min(63);
        ex.colour[t] = c;
        max_colour = max_colour.max(c);
    }

    lap(&mut ex.laps);
    // 7. Task order: (colour, place in the sweep).
    ex.order.clear();
    ex.order.extend(0..nt as u32);
    {
        let (colour, pos) = (&ex.colour, &ex.sweep_pos);
        ex.order.sort_unstable_by_key(|&t| (colour[t as usize], pos[t as usize]));
    }
    ex.rank.clear();
    ex.rank.resize(nt, 0);
    for (r, &t) in ex.order.iter().enumerate() {
        ex.rank[t as usize] = r as u32;
    }

    lap(&mut ex.laps);
    // 8. Dependency DAG: every conflict edge points from the earlier task to the later one.
    ex.succ_off.clear();
    ex.succ_off.resize(nt + 1, 0);
    ex.indeg.clear();
    ex.indeg.resize_with(nt, || AtomicU32::new(0));
    for e in ex.edges.iter_mut() {
        if ex.rank[e.0 as usize] > ex.rank[e.1 as usize] {
            *e = (e.1, e.0);
        }
        ex.succ_off[e.0 as usize + 1] += 1;
        *ex.indeg[e.1 as usize].get_mut() += 1;
    }
    let mut sum = 0u32;
    for c in ex.succ_off.iter_mut().skip(1) {
        let cnt = *c;
        *c = sum;
        sum += cnt;
    }
    ex.succ.clear();
    ex.succ.resize(sum as usize, 0);
    for &(u, v) in &ex.edges {
        let s = &mut ex.succ_off[u as usize + 1];
        ex.succ[*s as usize] = v;
        *s += 1;
    }

    lap(&mut ex.laps);
    // Task contexts.
    if ex.ctxs.len() < nt {
        ex.ctxs.resize_with(nt, TaskCtx::new);
    }
    for t in 0..nt {
        let c = &mut ex.ctxs[t];
        let b = ex.task_block[t];
        let members = ex.block_off[b as usize + 1] - ex.block_off[b as usize];
        c.gas = wd.gas;
        c.gas0 = wd.gas;
        for k in 0..NGAS {
            // A task's quota is its organisms' share of the gas, so the quotas of all
            // tasks together never exceed what the world has.
            c.quota[k] = wd.gas[k].max(0.0) * (members as f64 / n as f64) * 0.999999999;
        }
        c.cells = ex.block_box[b as usize];
        c.blocked = 0;
        c.unpublished = 0;
        // The task's random stream depends on where its block is, not on its number.
        let z = splitmix64(ex.leaf_key[b as usize].wrapping_mul(0x9E3779B97F4A7C15) ^ frame_seed);
        c.rng = JavaRandom { seed: (z ^ 0x5DEECE66D) & ((1 << 48) - 1) };
        c.task_index = ex.rank[t] as i32;
        c.ntasks = nt as i32;
        c.id_base = wd.NEXT_ID;
        c.ids_used = 0;
        c.clade_base = wd.NEXT_CLADE_PART;
        c.clades_used = 0;
        c.population_delta = 0;
        c.births.clear();
        c.removed.clear();
        c.deaths = 0;
        c.max_kills = -1;
        c.infections = 0;
        c.max_infected = -1;
        c.nanos = 0;
    }
    lap(&mut ex.laps);
    let plan_nanos = t_plan.elapsed().as_nanos() as u64;

    // 9. Run the DAG: roots first (largest first), successors as soon as they are free.
    let t_run = Instant::now();
    {
        struct Shared<'a> {
            list: &'a [JRef<Organism>],
            block_off: &'a [u32],
            block_items: &'a [u32],
            task_block: &'a [u32],
            succ_off: &'a [u32],
            succ: &'a [u32],
            indeg: &'a [AtomicU32],
            ctxs: SyncPtr<TaskCtx>,
        }
        unsafe fn run_task<'s>(scope: &rayon::Scope<'s>, sh: &'s Shared<'s>, t: u32) {
            let t0 = Instant::now();
            let c = sh.ctxs.0.add(t as usize);
            set_ctx(c);
            let b = sh.task_block[t as usize] as usize;
            for &i in &sh.block_items[sh.block_off[b] as usize..sh.block_off[b + 1] as usize] {
                let o = sh.list[i as usize];
                if !Organism::move_(o) {
                    (*c).removed.push(o);
                }
            }
            set_ctx(std::ptr::null_mut());
            (*c).nanos = t0.elapsed().as_nanos() as u64;
            for &s in &sh.succ[sh.succ_off[t as usize] as usize..sh.succ_off[t as usize + 1] as usize] {
                if sh.indeg[s as usize].fetch_sub(1, Ordering::AcqRel) == 1 {
                    scope.spawn(move |scope| unsafe { run_task(scope, sh, s) });
                }
            }
        }
        let sh = Shared {
            list,
            block_off: &ex.block_off,
            block_items: &ex.block_items,
            task_block: &ex.task_block,
            succ_off: &ex.succ_off,
            succ: &ex.succ,
            indeg: &ex.indeg,
            ctxs: SyncPtr(ex.ctxs.as_mut_ptr()),
        };
        let size = |t: u32| {
            let b = ex.task_block[t as usize] as usize;
            ex.block_off[b + 1] - ex.block_off[b]
        };
        let mut roots: Vec<u32> =
            ex.order.iter().copied().filter(|&t| ex.indeg[t as usize].load(Ordering::Relaxed) == 0).collect();
        roots.sort_by_key(|&t| std::cmp::Reverse(size(t)));
        let sh = &sh;
        pool.scope(|scope| {
            for &t in &roots {
                scope.spawn(move |scope| unsafe { run_task(scope, sh, t) });
            }
        });
    }
    let run_nanos = t_run.elapsed().as_nanos() as u64;

    // 10. Merge, in task order.
    let t_merge = Instant::now();
    let mut blocked = 0u64;
    let mut work = 0u64;
    let mut max_clades = 0i32;
    let mut population_delta = 0i32;
    let mut largest = 0u32;
    for r in 0..nt {
        let t = ex.order[r] as usize;
        let c = &mut ex.ctxs[t];
        for k in 0..NGAS {
            wd.gas[k] += c.gas[k] - c.gas0[k];
        }
        blocked += c.blocked + c.unpublished;
        work += c.nanos;
        max_clades = max_clades.max(c.clades_used);
        population_delta += c.population_delta;
        let st = &mut wd.worldStatistics;
        st.deathSum += c.deaths;
        st.deathLastTime += c.deaths;
        if c.max_kills > st.beingMostKillsNumber {
            st.beingMostKillsNumber = c.max_kills;
            st.beingMostKillsTime = st.time;
        }
        st.infectionsSum += c.infections;
        if c.max_infected > st.beingMostInfectionsNumber {
            st.beingMostInfectionsNumber = c.max_infected;
            st.beingMostInfectionsTime = st.time;
        }
        for &(child, parent) in &c.births {
            // The task gave the child a temporary ID; the final one is the next free ID,
            // as in Java, so IDs stay dense whatever the number of tasks.
            (*child.0)._ID = wd.NEXT_ID;
            wd.NEXT_ID = wd.NEXT_ID.wrapping_add(1);
            wd._organisms.add(child);
            if !parent.is_null() {
                wd.worldStatistics.eventOrganismBorn((*parent.0)._nTotalChildren);
            }
            wd.worldStatistics.eventOrganismCreated();
        }
        for &o in &c.removed {
            wd._organisms.remove(o);
            if wd.selected == o {
                wd.selected = JRef::null();
            }
        }
        let b = ex.task_block[t];
        largest = largest.max(ex.block_off[b as usize + 1] - ex.block_off[b as usize]);
    }
    wd.NEXT_CLADE_PART = wd.NEXT_CLADE_PART.wrapping_add(max_clades.wrapping_mul(nt as i32));
    wd._population += population_delta;
    if population_delta > 0 {
        wd.worldStatistics.eventPopulationIncrease(wd._population);
    } else if population_delta < 0 {
        wd.worldStatistics.eventPopulationDecrease(wd._population);
    }

    // Critical path: the longest chain of dependent tasks, in measured task time.
    ex.start.clear();
    ex.start.resize(nt, 0);
    let mut span = 0u64;
    ex.depth.clear();
    ex.depth.resize(nt, 1);
    let (mut span_depth, mut longest_task) = (0u32, 0u64);
    for r in 0..nt {
        let t = ex.order[r] as usize;
        let finish = ex.start[t] + ex.ctxs[t].nanos;
        longest_task = longest_task.max(ex.ctxs[t].nanos);
        if finish > span {
            span = finish;
            span_depth = ex.depth[t];
        }
        for &s in &ex.succ[ex.succ_off[t] as usize..ex.succ_off[t + 1] as usize] {
            if finish > ex.start[s as usize] {
                ex.start[s as usize] = finish;
                ex.depth[s as usize] = ex.depth[t] + 1;
            }
        }
    }
    ex.stats.span_tasks += span_depth as u64;
    ex.stats.longest_task_nanos += longest_task;

    let s = &mut ex.stats;
    s.frames += 1;
    s.tasks += nt as u64;
    s.largest_task = s.largest_task.max(largest);
    s.organisms += n as u64;
    s.blocked += blocked;
    s.edges += ex.edges.len() as u64;
    s.plan_nanos += plan_nanos;
    s.boxes_nanos += boxes_nanos;
    s.run_nanos += run_nanos;
    s.work_nanos += work;
    s.span_nanos += span;
    s.max_colours = s.max_colours.max(max_colour + 1);
    if cfg!(feature = "prof") {
        for t in 0..nt {
            let b = ex.block_box[t];
            s.widths[3] += (b[2] - b[0] + 1).max(0) as u64;
        }
    }
    s.merge_nanos += t_merge.elapsed().as_nanos() as u64;
}
