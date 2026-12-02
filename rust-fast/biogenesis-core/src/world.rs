//! The world: atmosphere, the set of organisms, the collision grid and one frame of time.
//!
//! This is Java's `World` written by hand (the translated organism code calls into it).
//! With one thread, `time()` moves the organisms one after another in Java's order and gives
//! bit-for-bit the same world as the Java program. With more threads, `parallel.rs` moves
//! distant organisms at the same time; then every access the organism code makes to shared
//! state (atmosphere, IDs, births and deaths, the collision grid) goes through the running
//! task's private context (`TaskCtx`) instead of the world's fields.
use crate::gen::{Organism, Utils};
use crate::java_hash_set::JavaHashSet;
use crate::rt::{gc, JRef, OutCorridor, VisibleWorldInterface};
use crate::stats::WorldStatistics;
use std::cell::Cell;

pub const O2: usize = 0;
pub const CO2: usize = 1;
pub const CH4: usize = 2;
pub const CO1: usize = 3;
pub const DETRITUS: usize = 4;
pub const N2: usize = 5;
pub const NH3: usize = 6;
pub const NGAS: usize = 7;

pub use crate::grid::{cell_range, Grid, CELL};

// ---- per-task context (parallel mode) ---------------------------------------------------------

/// What one parallel task may read and change while it moves its organisms.
#[repr(align(128))]
pub struct TaskCtx {
    /// The task's private copy of the atmosphere.
    pub gas: [f64; NGAS],
    /// How much of each gas the task may still remove (its quota).
    pub quota: [f64; NGAS],
    /// The atmosphere when the task started (the merge adds `gas - gas0` to the world).
    pub gas0: [f64; NGAS],
    /// The task's box in pixels (min x, min y, max x, max y): its organisms' queries must
    /// stay inside it.
    pub cells: [i32; 4],
    /// Queries that left `cells` (answered conservatively with "something is there").
    pub blocked: u64,
    /// Rectangles that left the task's box and were not published (see grid.rs).
    pub unpublished: u64,
    pub rng: crate::rt::JavaRandom,
    pub task_index: i32,
    pub ntasks: i32,
    pub id_base: i32,
    pub ids_used: i32,
    pub clade_base: i32,
    pub clades_used: i32,
    pub population_delta: i32,
    /// Children born (child, parent), in order.
    pub births: Vec<(JRef<Organism>, JRef<Organism>)>,
    /// Organisms whose `move()` returned false: to be removed from the world.
    pub removed: Vec<JRef<Organism>>,
    pub deaths: i64,
    pub max_kills: i32,
    pub infections: i64,
    pub max_infected: i32,
    pub nanos: u64,
}

impl TaskCtx {
    pub fn new() -> TaskCtx {
        TaskCtx {
            gas: [0.0; NGAS],
            quota: [0.0; NGAS],
            gas0: [0.0; NGAS],
            cells: [0; 4],
            blocked: 0,
            unpublished: 0,
            rng: crate::rt::JavaRandom::new(0),
            task_index: 0,
            ntasks: 1,
            id_base: 0,
            ids_used: 0,
            clade_base: 0,
            clades_used: 0,
            population_delta: 0,
            births: Vec::new(),
            removed: Vec::new(),
            deaths: 0,
            max_kills: -1,
            infections: 0,
            max_infected: -1,
            nanos: 0,
        }
    }
}

impl Default for TaskCtx {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static CTX: Cell<*mut TaskCtx> = const { Cell::new(std::ptr::null_mut()) };
}

/// The context of the task this thread is running, or null (exact mode).
#[inline(always)]
pub fn ctx() -> *mut TaskCtx {
    CTX.get()
}

#[inline]
pub fn set_ctx(c: *mut TaskCtx) {
    CTX.set(c);
    crate::rt::random::set_task_rng(if c.is_null() { std::ptr::null_mut() } else { unsafe { &mut (*c).rng } });
}

// ---- placing organisms in a new world --------------------------------------------------------

/// The organisms placed so far while a world is created, by grid cell.
///
/// Java's `genesisCheckHit` compares a new organism with every organism of the world, which
/// makes creating a world quadratic (100,000 organisms: most of a minute). Organisms don't
/// move during creation, so each one is listed once in the cells its rectangle covers and
/// a new organism is only compared with the organisms of its own cells.
pub struct Placement {
    max_w: i32,
    max_h: i32,
    stride: usize,
    cells: Vec<Vec<JRef<Organism>>>,
}

impl Placement {
    fn new(width: i32, height: i32) -> Placement {
        let max_w = (width.max(1) - 1) / CELL;
        let max_h = (height.max(1) - 1) / CELL;
        let stride = (max_w + 1) as usize;
        Placement { max_w, max_h, stride, cells: vec![Vec::new(); stride * (max_h + 1) as usize] }
    }
    /// Cells a rectangle covers. Rectangles outside the world land in the border cells, the
    /// same ones for any two rectangles that overlap out there.
    #[inline]
    fn range(&self, r: crate::rt::Rectangle) -> [i32; 4] {
        let cell = |v: i64, max: i32| (v.div_euclid(CELL as i64)).clamp(0, max as i64) as i32;
        let (x0, y0) = (r.x as i64, r.y as i64);
        let (x1, y1) = (x0 + r.width.max(0) as i64, y0 + r.height.max(0) as i64);
        [cell(x0, self.max_w), cell(y0, self.max_h), cell(x1, self.max_w), cell(y1, self.max_h)]
    }
    unsafe fn insert(&mut self, o: JRef<Organism>) {
        let [x0, y0, x1, y1] = self.range((*o.0).__super);
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.cells[y as usize * self.stride + x as usize].push(o);
            }
        }
    }
    unsafe fn overlaps(&self, r: crate::rt::Rectangle, except: JRef<Organism>) -> bool {
        let [x0, y0, x1, y1] = self.range(r);
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &b in &self.cells[y as usize * self.stride + x as usize] {
                    if b != except && r.intersects_R((*b.0).__super) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

// ---- the world --------------------------------------------------------------------------------

pub struct World {
    pub _width: i32,
    pub _height: i32,
    /// All organisms, dead ones (corpses) included, in a Java-ordered hash set.
    pub _organisms: JavaHashSet,
    pub _population: i32,
    pub NEXT_ID: i32,
    pub NEXT_CLADE_PART: i32,
    /// Frame counter: 256 frames are one time unit.
    pub nFrames: i32,
    pub gas: [f64; NGAS],
    pub _corridorexists: bool,
    pub worldStatistics: WorldStatistics,
    pub grid: Grid,
    /// The organism the user selected (kept alive by the GC, cleared when it is removed).
    pub selected: JRef<Organism>,
    /// Organisms in world order at the start of the current frame (reused buffer).
    pub frame_list: Vec<JRef<Organism>>,
    /// Total frames since genesis (never reset, unlike `nFrames`).
    pub total_frames: u64,
    pub executor: crate::parallel::Executor,
    /// How many times bigger than Java's world (7200 x 7200) this world is. The starting
    /// atmosphere is Java's times this, and every formula that looks at an amount of gas
    /// (how much a plant can take, the thresholds of the reactions) looks at the amount
    /// per Java-sized world, so organisms live in the same chemistry at any size.
    /// 1 (Java's size, or scaling switched off) gives Java's arithmetic bit for bit.
    pub scale: f64,
    /// Only while `genesis` runs: the organisms placed so far, by cell.
    pub placement: Option<Placement>,
}

macro_rules! in_task {
    ($c:ident => $task:block else $direct:block) => {{
        let $c = ctx();
        if !$c.is_null() {
            let $c = &mut *$c;
            $task
        } else {
            $direct
        }
    }};
}

impl World {
    /// `new World(...)` followed by nothing: call `genesis()` to populate it.
    pub fn new() -> JRef<World> {
        let (w, h) = unsafe { (Utils::WORLD_WIDTH, Utils::WORLD_HEIGHT) };
        let world = World {
            _width: w,
            _height: h,
            _organisms: JavaHashSet::new(),
            _population: 0,
            NEXT_ID: 0,
            NEXT_CLADE_PART: 0,
            nFrames: 0,
            gas: [0.0; NGAS],
            _corridorexists: false,
            worldStatistics: WorldStatistics::new(),
            grid: Grid::new(w, h),
            selected: JRef::null(),
            frame_list: Vec::new(),
            total_frames: 0,
            executor: crate::parallel::Executor::new(),
            scale: 1.0,
            placement: None,
        };
        JRef(Box::into_raw(Box::new(world)))
    }

    /// Frees a world made by `new()` (its organisms are freed by the next collection).
    pub unsafe fn destroy(w: JRef<World>) {
        (*w.0)._organisms.clear();
        gc::collect(&[], &[], None);
        drop(Box::from_raw(w.0));
    }

    /// Frees a world that was never made current (a load that failed): the organisms of
    /// the world in use stay alive; this world's are freed by the next collection.
    pub unsafe fn destroy_keeping_others(w: JRef<World>) {
        drop(Box::from_raw(w.0));
    }

    // -- fields the organism code reads directly --

    #[inline(always)]
    pub unsafe fn get__width(w: JRef<World>) -> i32 {
        (*w.p())._width
    }
    #[inline(always)]
    pub unsafe fn get__height(w: JRef<World>) -> i32 {
        (*w.p())._height
    }
    #[inline(always)]
    pub unsafe fn get__corridorexists(w: JRef<World>) -> bool {
        (*w.p())._corridorexists
    }
    #[inline(always)]
    pub unsafe fn get__visibleWorld(_w: JRef<World>) -> VisibleWorldInterface {
        VisibleWorldInterface
    }
    #[inline(always)]
    unsafe fn gas_value(w: JRef<World>, g: usize) -> f64 {
        // What the organism code sees is the amount per Java-sized world.
        let c = ctx();
        if !c.is_null() {
            (*c).gas[g] / (*w.p()).scale
        } else {
            (*w.p()).gas[g] / (*w.p()).scale
        }
    }
    #[inline(always)]
    pub unsafe fn get__O2(w: JRef<World>) -> f64 {
        Self::gas_value(w, O2)
    }
    #[inline(always)]
    pub unsafe fn get__CO2(w: JRef<World>) -> f64 {
        Self::gas_value(w, CO2)
    }
    #[inline(always)]
    pub unsafe fn get__CH4(w: JRef<World>) -> f64 {
        Self::gas_value(w, CH4)
    }
    #[inline(always)]
    pub unsafe fn get__CO1(w: JRef<World>) -> f64 {
        Self::gas_value(w, CO1)
    }
    #[inline(always)]
    pub unsafe fn get__detritus(w: JRef<World>) -> f64 {
        Self::gas_value(w, DETRITUS)
    }
    #[inline(always)]
    pub unsafe fn get__N2(w: JRef<World>) -> f64 {
        Self::gas_value(w, N2)
    }
    #[inline(always)]
    pub unsafe fn get__NH3(w: JRef<World>) -> f64 {
        Self::gas_value(w, NH3)
    }

    // -- simple getters --

    #[inline(always)]
    pub unsafe fn getWidth(w: JRef<World>) -> i32 {
        (*w.p())._width
    }
    #[inline(always)]
    pub unsafe fn getHeight(w: JRef<World>) -> i32 {
        (*w.p())._height
    }
    #[inline(always)]
    pub unsafe fn getTime(w: JRef<World>) -> i64 {
        (*w.p()).worldStatistics.time
    }
    #[inline(always)]
    pub unsafe fn getFrame(w: JRef<World>) -> i64 {
        (*w.p()).nFrames as i64
    }
    #[inline]
    pub unsafe fn getNewId(w: JRef<World>) -> i32 {
        in_task!(c => {
            // Strided IDs: no shared counter, and IDs don't depend on thread scheduling.
            let id = c.id_base + c.ids_used * c.ntasks + c.task_index;
            c.ids_used += 1;
            id
        } else {
            let w = &mut *w.p();
            let id = w.NEXT_ID;
            w.NEXT_ID += 1;
            id
        })
    }
    #[inline]
    pub unsafe fn getNewCladePart(w: JRef<World>) -> i32 {
        in_task!(c => {
            let id = c.clade_base + c.clades_used * c.ntasks + c.task_index;
            c.clades_used += 1;
            id
        } else {
            let w = &mut *w.p();
            let id = w.NEXT_CLADE_PART;
            w.NEXT_CLADE_PART += 1;
            id
        })
    }
    pub unsafe fn getPopulation(w: JRef<World>) -> i32 {
        (*w.p())._population
    }

    // -- population --

    pub unsafe fn increasePopulation(w: JRef<World>) {
        in_task!(c => { c.population_delta += 1; } else {
            let w = &mut *w.p();
            w._population += 1;
            w.worldStatistics.eventPopulationIncrease(w._population);
        })
    }
    pub unsafe fn decreasePopulation(w: JRef<World>) {
        in_task!(c => { c.population_delta -= 1; } else {
            let w = &mut *w.p();
            w._population -= 1;
            w.worldStatistics.eventPopulationDecrease(w._population);
        })
    }

    // -- atmosphere --

    /// `changeX(q)`: adds q (maybe negative) to a gas.
    #[inline(always)]
    unsafe fn change(w: JRef<World>, g: usize, q: f64) {
        let c = ctx();
        if !c.is_null() {
            (*c).gas[g] += q;
        } else {
            (*w.p()).gas[g] += q;
        }
    }
    /// Removes up to q of a gas, `limit` being Java's upper bound for this operation.
    /// Returns the amount removed. In a task the amount is also capped by the task's quota.
    #[inline(always)]
    unsafe fn take(w: JRef<World>, g: usize, amount: impl FnOnce(f64) -> f64) -> f64 {
        let c = ctx();
        if !c.is_null() {
            let c = &mut *c;
            let mut q = amount(c.gas[g]);
            if q > c.quota[g] {
                q = c.quota[g];
            }
            c.gas[g] -= q;
            c.quota[g] -= q;
            q
        } else {
            let w = &mut *w.p();
            let q = amount(w.gas[g]);
            w.gas[g] -= q;
            q
        }
    }

    pub unsafe fn addCO2(w: JRef<World>, q: f64) {
        Self::change(w, CO2, q)
    }
    pub unsafe fn addCH4(w: JRef<World>, q: f64) {
        Self::change(w, CH4, q)
    }
    pub unsafe fn addCO1(w: JRef<World>, q: f64) {
        Self::change(w, CO1, q)
    }
    pub unsafe fn addDetritus(w: JRef<World>, q: f64) {
        Self::change(w, DETRITUS, q)
    }
    pub unsafe fn addN2(w: JRef<World>, q: f64) {
        Self::change(w, N2, q)
    }
    pub unsafe fn addNH3(w: JRef<World>, q: f64) {
        Self::change(w, NH3, q)
    }
    pub unsafe fn decreaseCO2(w: JRef<World>, q: f64) {
        Self::take(w, CO2, |x| jmin(q, x));
    }
    pub unsafe fn decreaseCH4(w: JRef<World>, q: f64) {
        Self::take(w, CH4, |x| jmin(q, x));
    }
    pub unsafe fn decreaseCO1(w: JRef<World>, q: f64) {
        Self::take(w, CO1, |x| jmin(q, x));
    }
    pub unsafe fn decreaseDetritus(w: JRef<World>, q: f64) {
        Self::take(w, DETRITUS, |x| jmin(q, x));
    }
    pub unsafe fn decreaseN2(w: JRef<World>, q: f64) {
        Self::take(w, N2, |x| jmin(q, x));
    }
    pub unsafe fn decreaseNH3(w: JRef<World>, q: f64) {
        Self::take(w, NH3, |x| jmin(q, x));
    }
    pub unsafe fn convertCO2ToO2(w: JRef<World>, q: f64) -> f64 {
        let d = Self::take(w, CO2, |x| jmin(q, x));
        Self::change(w, O2, d);
        d
    }
    pub unsafe fn respiration(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, O2, -q);
        Self::change(w, CO2, q);
        q
    }
    pub unsafe fn decomposition(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, O2, -q);
        Self::change(w, CH4, q);
        q
    }
    pub unsafe fn energyuse(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, O2, -q);
        Self::change(w, CO1, q);
        q
    }
    pub unsafe fn detritusproduction(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, O2, -q);
        Self::change(w, DETRITUS, q);
        q
    }
    pub unsafe fn nitrogenrelease(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, N2, q);
        q
    }
    pub unsafe fn ammoniarelease(w: JRef<World>, q: f64) -> f64 {
        Self::change(w, NH3, q);
        q
    }
    #[inline(always)]
    unsafe fn drain(w: JRef<World>, g: usize, q: f64) -> f64 {
        let div = Utils::DRAIN_SUBS_DIVISOR as f64;
        let k = (*w.p()).scale;
        let q = Self::take(w, g, |x| jmin(jmin(q, q * (x / k) / div), x));
        Self::change(w, O2, q);
        q
    }
    pub unsafe fn photosynthesis(w: JRef<World>, q: f64) -> f64 {
        Self::drain(w, CO2, q)
    }
    pub unsafe fn methanotrophy(w: JRef<World>, q: f64) -> f64 {
        Self::drain(w, CH4, q)
    }
    pub unsafe fn COphotosynthesis(w: JRef<World>, q: f64) -> f64 {
        Self::drain(w, CO1, q)
    }
    pub unsafe fn filterfeeding(w: JRef<World>, q: f64) -> f64 {
        Self::drain(w, DETRITUS, q)
    }
    pub unsafe fn nitrogenfixation(w: JRef<World>, q: f64) -> f64 {
        let k = (*w.p()).scale;
        Self::take(w, N2, |x| jmin(jmin(10.0, q * (x / k)), x))
    }
    pub unsafe fn ammoniafixation(w: JRef<World>, q: f64) -> f64 {
        let k = (*w.p()).scale;
        Self::take(w, NH3, |x| jmin(jmin(10.0, q * (x / k)), x))
    }

    // -- organisms --

    /// Populates the world with a new set of random organisms (Java's `genesis()`).
    /// `organisms`: how many to create (None: the parameter, times the world's scale).
    pub unsafe fn genesis(w: JRef<World>, organisms: Option<i32>) {
        let k = (*w.p()).scale;
        {
            let wd = &mut *w.p();
            wd.nFrames = 0;
            wd.total_frames = 0;
            wd.gas[O2] = Utils::INITIAL_O2 * k;
            wd.gas[CO2] = Utils::INITIAL_CO2 * k;
            wd.gas[CH4] = Utils::INITIAL_CH4 * k;
            wd.gas[CO1] = Utils::INITIAL_CO1 * k;
            wd.gas[DETRITUS] = Utils::INITIAL_DETRITUS * k;
            wd.gas[N2] = Utils::INITIAL_N2 * k;
            wd.gas[NH3] = Utils::INITIAL_NH3 * k;
            wd.NEXT_ID = 0;
            wd.NEXT_CLADE_PART = 0;
            wd._population = 0;
            wd.selected = JRef::null();
            wd._organisms.clear();
            wd._width = Utils::WORLD_WIDTH;
            wd._height = Utils::WORLD_HEIGHT;
            wd.grid = Grid::new(wd._width, wd._height);
            wd.worldStatistics = WorldStatistics::new();
        }
        (*w.p()).placement = Some(Placement::new((*w.p())._width, (*w.p())._height));
        let count = organisms.unwrap_or_else(|| (Utils::INITIAL_ORGANISMS as f64 * k).round() as i32);
        for _ in 0..count {
            let b = Organism::new_W(w);
            // Only add the new organism if it can be placed in the world
            if Organism::randomCreate(b) {
                Self::addOrganism(w, b, JRef::null());
            }
        }
        (*w.p()).placement = None;
    }

    pub unsafe fn addOrganism(w: JRef<World>, child: JRef<Organism>, parent: JRef<Organism>) {
        in_task!(c => {
            c.births.push((child, parent));
            c.population_delta += 1;
        } else {
            let wd = &mut *w.p();
            wd._organisms.add(child);
            if cfg!(feature = "prof") && !parent.is_null() {
                // How big is a newborn next to its parent, and how far away is it put?
                let (c, p) = ((*child.0).__super, (*parent.0).__super);
                let (cs, ps) = (c.width.max(c.height) as f64, p.width.max(p.height) as f64);
                let far = ((*child.0)._dCenterX - (*parent.0)._dCenterX)
                    .abs()
                    .max(((*child.0)._dCenterY - (*parent.0)._dCenterY).abs())
                    + cs / 2.0;
                let st = &mut crate::prof::BIRTH;
                st[0] += 1.0;
                st[1] = st[1].max(cs / ps.max(1.0));
                st[2] = st[2].max(cs - ps);
                st[3] = st[3].max(far - ps * 0.5);
                st[4] = st[4].max(far / ps.max(1.0));
                st[5] += (cs > ps) as u8 as f64;
                st[6] = st[6].max(cs);
            }
            if let Some(g) = wd.placement.as_mut() {
                g.insert(child);
            }
            if !parent.is_null() {
                wd.worldStatistics.eventOrganismBorn((*parent.0)._nTotalChildren);
            }
            wd.worldStatistics.eventOrganismCreated();
            Self::increasePopulation(w);
        })
    }

    pub unsafe fn organismHasDied(w: JRef<World>, _dying: JRef<Organism>, killing: JRef<Organism>) {
        let kills = if killing.is_null() { None } else { Some((*killing.0)._nTotalKills) };
        in_task!(c => {
            c.deaths += 1;
            if let Some(k) = kills { c.max_kills = c.max_kills.max(k); }
        } else {
            (*w.p()).worldStatistics.eventOrganismDie(kills);
        })
    }

    pub unsafe fn organismHasBeenInfected(w: JRef<World>, _infected: JRef<Organism>, infecting: JRef<Organism>) {
        let n = if infecting.is_null() { None } else { Some((*infecting.0)._nTotalInfected) };
        in_task!(c => {
            c.infections += 1;
            if let Some(k) = n { c.max_infected = c.max_infected.max(k); }
        } else {
            (*w.p()).worldStatistics.eventOrganismInfects(n);
        })
    }

    #[inline(always)]
    pub unsafe fn checkHitCorridor(_w: JRef<World>, _org: JRef<Organism>) -> OutCorridor {
        OutCorridor
    }

    /// Used when placing random or pasted organisms: checks all organisms of the world.
    pub unsafe fn genesisCheckHit(w: JRef<World>, b1: JRef<Organism>) -> JRef<Organism> {
        let r = (*b1.p()).__super;
        if let Some(g) = &(*w.p()).placement {
            // While a world is being created nothing moves, so the organisms placed so far
            // are looked up by cell. The answer is only "something overlaps or not", so it
            // is the same as scanning them all.
            return if g.overlaps(r, b1) { b1 } else { JRef::null() };
        }
        for b in (*w.p())._organisms.iter() {
            if b1 != b && r.intersects_R((*b.0).__super) {
                return b1;
            }
        }
        JRef::null()
    }

    /// Java's `OrganismBuckets.findFirst`: the first organism near `o` that `matcher` accepts.
    /// Candidates come from the cells `o`'s current rectangle covers, row by row, each cell
    /// in world order.
    #[inline(always)]
    unsafe fn find_first(
        w: JRef<World>,
        o: JRef<Organism>,
        mut matcher: impl FnMut(JRef<Organism>, crate::rt::Rectangle) -> bool,
    ) -> JRef<Organism> {
        let grid = &(*w.p()).grid;
        let rect = (*o.0).__super;
        let [minx, miny, maxx, maxy] = cell_range(rect, grid.max_w, grid.max_h);
        let c = ctx();
        if !c.is_null() {
            // A task may only look at its own part of the grid: other threads may be changing
            // the organisms elsewhere. Outside it, answer "something is there".
            let b = &(*c).cells;
            let outside = (rect.x < b[0])
                | (rect.y < b[1])
                | (rect.x as i64 + rect.width as i64 > b[2] as i64)
                | (rect.y as i64 + rect.height as i64 > b[3] as i64);
            if minx <= maxx && miny <= maxy && outside {
                (*c).blocked += 1;
                if std::env::var_os("BIOGENESIS_DEBUG_BLOCKED").is_some() {
                    let q = &*o.0;
                    eprintln!(
                        "blocked: {} rect {:?} cells {:?} task box {:?} v=({:.2},{:.2}) growth {} hasGrown {} segments {} infected {}",
                        if q.__idx == u32::MAX { "newborn" } else { "mover" },
                        rect, [minx, miny, maxx, maxy], b, q.dx, q.dy, q._growthRatio, q.hasGrown, q._segments,
                        !q._infectedGeneticCode.is_null()
                    );
                }
                return o;
            }
        }
        let mut y = miny;
        while y <= maxy {
            let mut x = minx;
            while x <= maxx {
                for &i in grid.cell(x, y) {
                    // Every matcher starts with "another organism whose rectangle intersects":
                    // that part is tested here, against the mirror.
                    let r = grid.rects.get_unchecked(i as usize).load();
                    if rect.intersects_R(r) {
                        let m = *grid.orgs.get_unchecked(i as usize);
                        if m != o && matcher(m, r) {
                            return m;
                        }
                    }
                }
                x += 1;
            }
            y += 1;
        }
        JRef::null()
    }

    /// Bounding-box test only (used when placing children).
    pub unsafe fn fastCheckHit(w: JRef<World>, b1: JRef<Organism>) -> JRef<Organism> {
        Self::find_first(w, b1, |_, _| true)
    }

    /// Like `fastCheckHit`, ignoring the organism's parent and children (transformations).
    pub unsafe fn transformCheckHit(w: JRef<World>, b1: JRef<Organism>) -> JRef<Organism> {
        Self::find_first(w, b1, |org, _| {
            (*b1.0)._ID != (*org.0)._parentID && (*b1.0)._parentID != (*org.0)._ID
        })
    }

    /// The organism that touches `org1`, or null. Touching has side effects (`contact`).
    pub unsafe fn checkHit(w: JRef<World>, org1: JRef<Organism>) -> JRef<Organism> {
        use crate::prof;
        let t0 = prof::now();
        prof::count(prof::QUERIES, 1);
        // The tests are free of side effects until `contact` acts, so their order is free:
        // the ones that need nothing of the other organism come first.
        if !((*org1.0)._energy >= Utils::tol) {
            prof::add_time(prof::CHECK_HIT, t0);
            return JRef::null();
        }
        let query = crate::rt::touch::begin_query();
        let r = Self::find_first(w, org1, |c, rc| {
            prof::count(prof::RECT_HITS, 1);
            crate::rt::touch::reaches(org1, c, rc, query) && {
                prof::count(prof::CANDIDATES, 1);
                (*c.0)._energy >= Utils::tol && crate::rt::touch::contact(org1, c, query)
            }
        });
        prof::add_time(prof::CHECK_HIT, t0);
        r
    }

    // -- time --

    /// Executes one frame.
    pub unsafe fn time(w: JRef<World>) {
        let t_frame = std::time::Instant::now();
        let wd = &mut *w.p();
        let mut list = std::mem::take(&mut wd.frame_list);
        wd._organisms.to_vec(&mut list);
        crate::grid::BUILD_NANOS[5].fetch_add(t_frame.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        let threads = wd.executor.threads();
        if threads > 1 {
            wd.executor.ensure_pool();
        }
        wd.grid.build(&list, if threads > 1 { wd.executor.pool() } else { None });
        wd.executor.stats.grid_nanos += t_frame.elapsed().as_nanos() as u64;
        if threads > 1 {
            crate::parallel::run_frame(w, &list);
        } else {
            for &b in &list {
                let t0 = crate::prof::now();
                let alive = Organism::move_(b);
                crate::prof::add_time(crate::prof::MOVE, t0);
                if !alive {
                    let wd = &mut *w.p();
                    wd._organisms.remove(b);
                    if wd.selected == b {
                        wd.selected = JRef::null();
                    }
                }
            }
        }
        let wd = &mut *w.p();
        wd.frame_list = list;
        // Reactions turning CO2 and CH4 into each other, detritus into CO2, and CO into CO2
        let g = &mut wd.gas;
        let x = jmin(g[CO2] / Utils::CO2_TO_CH4_DIVISOR as f64, g[CO2]);
        g[CO2] -= x;
        g[CH4] += x;
        let y = jmin(g[CH4] / Utils::CH4_TO_CO2_DIVISOR as f64, g[CH4]);
        g[CH4] -= y;
        g[CO2] += y;
        // (500 per Java-sized world)
        let k500 = 500.0 * wd.scale;
        if g[DETRITUS] > g[CO2] + k500 {
            let s = jmin(
                (g[DETRITUS] + (g[DETRITUS] - (g[CO2] + k500))) / Utils::DETRITUS_TO_CO2_DIVISOR as f64,
                g[DETRITUS],
            );
            g[DETRITUS] -= s;
            g[CO2] += s;
        } else {
            let z = jmin(g[DETRITUS] / Utils::DETRITUS_TO_CO2_DIVISOR as f64, g[DETRITUS]);
            g[DETRITUS] -= z;
            g[CO2] += z;
        }
        if g[CO1] > g[CO2] {
            let v = jmin((g[CO1] + (g[CO1] - g[CO2])) / Utils::CO1_TO_CO2_DIVISOR as f64, g[CO1]);
            g[CO1] -= v;
            g[CO2] += v;
        } else {
            let v = jmin(g[CO1] / Utils::CO1_TO_CO2_DIVISOR as f64, g[CO1]);
            g[CO1] -= v;
            g[CO2] += v;
        }
        wd.nFrames += 1;
        wd.total_frames += 1;
        if wd.nFrames % 256 == 0 {
            wd.nFrames = 0;
            let clades = Self::distinct_clades(w);
            (*w.p()).worldStatistics.eventTime(clades);
        }
        // Free what the frame left unreachable (dead organisms' bodies, unused genetic codes).
        let wd = &mut *w.p();
        if wd.total_frames % 16 == 0 {
            let mut roots = std::mem::take(&mut wd.frame_list);
            wd._organisms.to_vec(&mut roots);
            let extra = [wd.selected];
            gc::collect(&roots, &extra, if threads > 1 { wd.executor.pool() } else { None });
            wd.frame_list = roots;
        }
        wd.executor.stats.frame_nanos += t_frame.elapsed().as_nanos() as u64;
        wd.executor.stats.all_frames += 1;
    }

    unsafe fn distinct_clades(w: JRef<World>) -> i32 {
        let mut set = std::collections::HashSet::new();
        for o in (*w.p())._organisms.iter() {
            if (*o.0).alive {
                let code = (*o.0)._geneticCode;
                if !code.is_null() {
                    set.insert((*code.0)._cladeID.clone());
                }
            }
        }
        set.len() as i32
    }

    /// Kills all organisms.
    pub unsafe fn killAll(w: JRef<World>) {
        let list: Vec<_> = (*w.p())._organisms.iter().collect();
        for o in list {
            if (*o.0).alive {
                Organism::die(o, JRef::null());
            }
        }
    }

    /// Removes all corpses, returning their matter to the atmosphere.
    pub unsafe fn disperseAll(w: JRef<World>) {
        let list: Vec<_> = (*w.p())._organisms.iter().collect();
        for o in list {
            if !(*o.0).alive {
                Organism::useBreathing(o, (*o.0)._energy);
                Organism::useNitrogen(o, (*o.0)._nitrogenStored);
            }
        }
    }
}

/// `Math.min(double, double)`.
#[inline(always)]
fn jmin(a: f64, b: f64) -> f64 {
    crate::rt::jmath::min_dd(a, b)
}
