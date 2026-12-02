//! The simulation runs on its own thread, so a slow simulation frame never freezes the
//! window and a slow draw never slows the simulation. The window sends commands through a
//! channel and receives finished frames: ready-made instance buffers that it only uploads.
//!
//! The geometry is built here, in parallel, at most `PUBLISH_HZ` times a second. Each
//! segment carries how far its organism moved and turned since the frame published before,
//! so the GPU can glide between published frames (see the shader in `render.rs`).
use biogenesis_core::gen::{Organism, Utils};
use biogenesis_core::parallel::STACK_SIZE;
use biogenesis_core::rt::JRef;
use biogenesis_core::sim::{Settings, Sim};
use biogenesis_core::tools::OrganismInfo;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const PUBLISH_HZ: f64 = 60.0;
/// Organisms that moved this far between two published frames (pasted, ID reused) are not
/// interpolated: the shader would draw a streak across the world.
const TELEPORT: f32 = 256.0;

/// One segment of an organism (one instance of the quad the GPU draws).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Instance {
    pub p1: [f32; 2],
    pub p2: [f32; 2],
    /// The organism's centre now.
    pub center: [f32; 2],
    /// How far the centre moved since the frame published before.
    pub motion: [f32; 2],
    /// How far the organism turned since then, in radians.
    pub turn: f32,
    pub color: [u8; 4],
}

pub enum Cmd {
    Pause(bool),
    /// Run one frame while paused.
    Step,
    /// 0 = one per physical core, 1 = exact Java order.
    Threads(usize),
    /// Frames per second limit (None: as fast as possible).
    Limit(Option<f64>),
    Render(bool),
    /// Pixels per world unit: organisms smaller than two pixels are drawn as dots.
    Zoom(f32),
    NewWorld(Settings),
    Save(PathBuf),
    Load(PathBuf),
    /// Select the organism at a world position (none there: deselect).
    Select(i32, i32),
    Deselect,
    Feed,
    Weaken,
    Kill,
    Reproduce,
    Rejuvenate,
    Revive,
    Disperse,
    /// Put the selected organism's genetic code in `Frame::copied`.
    Copy,
    ExportSelected(PathBuf),
    Paste(String, i32, i32),
    CreateRandom(i32, i32),
    Import(i32, i32, PathBuf),
    KillAll,
    DisperseAll,
    /// Increase (true) or decrease a gas by Java's 1000 units.
    ChangeGas(usize, bool),
    SetParameter(String, String),
}

#[derive(Clone, Default)]
pub struct Stats {
    pub frames: u64,
    pub population: i32,
    pub organisms: usize,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
    pub threads: usize,
    pub ms_per_frame: f64,
    pub frames_per_second: f64,
    pub gas: [f64; 7],
    pub time: i64,
    pub paused: bool,
    pub clades: i32,
    pub created: i64,
    pub births: i64,
    pub deaths: i64,
    pub infections: i64,
    pub max_population: i32,
    pub min_population: i32,
}

/// One point of the statistics graphs (one per time unit).
#[derive(Clone, Copy)]
pub struct HistoryPoint {
    pub time: i64,
    pub population: i32,
    pub clades: i32,
    pub gas: [f64; 7],
}

pub struct Frame {
    pub instances: Vec<Instance>,
    pub stats: Stats,
    /// Seconds between this frame and the one published before (the glide duration).
    pub interval: f32,
    pub has_geometry: bool,
    pub selected: Option<OrganismInfo>,
    pub history: Arc<Vec<HistoryPoint>>,
    /// Results of file and edit commands since the last frame.
    pub messages: Vec<String>,
    /// The genetic code a Copy command produced.
    pub copied: Option<String>,
}

pub struct SimHandle {
    pub tx: Sender<Cmd>,
    pub latest: Arc<Mutex<Option<Frame>>>,
    /// Instance buffers handed back for reuse.
    pub recycle: Sender<Vec<Instance>>,
}

pub fn start(settings: Settings) -> SimHandle {
    let (tx, rx) = std::sync::mpsc::channel();
    let (recycle, recycled) = std::sync::mpsc::channel();
    let latest = Arc::new(Mutex::new(None));
    let out = latest.clone();
    std::thread::Builder::new()
        .name("biogenesis-sim".into())
        .stack_size(STACK_SIZE)
        .spawn(move || run(settings, rx, recycled, out))
        .expect("start simulation thread");
    SimHandle { tx, latest, recycle }
}

/// Where an organism was in the frame published before, sorted by ID.
#[derive(Clone, Copy)]
struct Prev {
    id: i32,
    x: f32,
    y: f32,
    theta: f64,
}

fn run(mut settings: Settings, rx: Receiver<Cmd>, recycled: Receiver<Vec<Instance>>, out: Arc<Mutex<Option<Frame>>>) {
    let mut sim = Sim::genesis(&settings);
    let mut paused = false;
    let mut render = true;
    let mut zoom = 1.0f32;
    let mut limit: Option<f64> = None;
    let mut prev: Vec<Prev> = Vec::new();
    let mut next_prev: Vec<Prev> = Vec::new();
    let mut last_publish = Instant::now() - Duration::from_secs(1);
    let mut deadline = Instant::now();
    let mut rate_t = Instant::now();
    let mut rate_frames = 0u64;
    let mut stats = Stats::default();
    let mut dirty = true;
    let mut history: Arc<Vec<HistoryPoint>> = Arc::new(Vec::new());
    let mut messages: Vec<String> = Vec::new();
    let mut copied: Option<String> = None;
    // Messages that must survive a publish that had to be merged into the next one.
    loop {
        let mut step_once = false;
        // Commands: without blocking while running, waiting for one while paused.
        loop {
            let cmd = if paused && !dirty {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(c) => c,
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match rx.try_recv() {
                    Ok(c) => c,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            };
            dirty = true;
            match cmd {
                Cmd::Pause(p) => paused = p,
                Cmd::Step => step_once = true,
                Cmd::Threads(n) => sim.set_threads(n),
                Cmd::Limit(l) => {
                    limit = l;
                    deadline = Instant::now();
                }
                Cmd::Render(r) => render = r,
                Cmd::Zoom(z) => zoom = z,
                Cmd::NewWorld(s) => {
                    settings = s;
                    drop(sim);
                    sim = Sim::genesis(&settings);
                    prev.clear();
                    history = Arc::new(Vec::new());
                    messages.push(format!(
                        "New world {} x {}, {} organisms, seed {}",
                        settings.width,
                        settings.height,
                        sim.population(),
                        settings.seed
                    ));
                }
                Cmd::Save(path) => messages.push(match sim.save(&path) {
                    Ok(()) => format!("Saved {}", path.display()),
                    Err(e) => format!("Could not save: {e}"),
                }),
                Cmd::Load(path) => messages.push(match sim.load_replace(&path) {
                    Ok(()) => {
                        prev.clear();
                        history = Arc::new(Vec::new());
                        format!("Loaded {}", path.display())
                    }
                    Err(e) => format!("Could not load: {e}"),
                }),
                Cmd::Select(x, y) => {
                    sim.select_at(x, y);
                }
                Cmd::Deselect => sim.deselect(),
                Cmd::Feed => sim.feed(),
                Cmd::Weaken => sim.weaken(),
                Cmd::Kill => sim.kill(),
                Cmd::Reproduce => sim.reproduce(),
                Cmd::Rejuvenate => sim.rejuvenate(),
                Cmd::Revive => sim.revive(),
                Cmd::Disperse => sim.disperse(),
                Cmd::Copy => {
                    copied = sim.copy_selected();
                    if copied.is_some() {
                        messages.push("Organism copied".into());
                    }
                }
                Cmd::ExportSelected(path) => {
                    let id = sim.selected_info().map(|i| i.id);
                    messages.push(match id {
                        None => "No organism selected".to_string(),
                        Some(id) => match sim.export_organism(Some(id), &path) {
                            Ok(()) => format!("Exported organism {id} to {}", path.display()),
                            Err(e) => format!("Could not export: {e}"),
                        },
                    })
                }
                Cmd::Paste(text, x, y) => messages.push(match sim.paste(&text, x, y) {
                    Ok(true) => "Organism pasted".to_string(),
                    Ok(false) => "No room for the organism there".to_string(),
                    Err(e) => format!("Could not paste: {e}"),
                }),
                Cmd::CreateRandom(x, y) => {
                    if !sim.create_random(x, y) {
                        messages.push("No room for an organism there".into());
                    }
                }
                Cmd::Import(x, y, path) => messages.push(match sim.import_organism(&path, x, y) {
                    Ok(true) => format!("Imported {}", path.display()),
                    Ok(false) => "No room for the organism there".to_string(),
                    Err(e) => format!("Could not import: {e}"),
                }),
                Cmd::KillAll => sim.kill_all(),
                Cmd::DisperseAll => sim.disperse_all(),
                Cmd::ChangeGas(g, up) => sim.change_gas(g, up),
                Cmd::SetParameter(name, value) => {
                    if !Sim::set_parameter(&name, &value) {
                        messages.push(format!("{name}: \"{value}\" is not a valid value"));
                    }
                }
            }
        }

        if !paused || step_once {
            // Deadline-based pacing: wait only if the deadline hasn't passed yet, so slow
            // frames don't build up extra delay.
            if let (Some(fps), false) = (limit, step_once) {
                let now = Instant::now();
                if deadline > now {
                    std::thread::sleep(deadline - now);
                }
                deadline = deadline.max(now - Duration::from_millis(50)) + Duration::from_secs_f64(1.0 / fps);
            }
            sim.step();
            rate_frames += 1;
            dirty = true;
            // One point of the statistics graphs per time unit.
            let time = sim.time();
            if history.last().map_or(true, |h| h.time != time) {
                let mut gas = [0.0; 7];
                for (g, v) in gas.iter_mut().enumerate() {
                    *v = sim.gas(g);
                }
                let h = Arc::make_mut(&mut history);
                if h.len() >= 20_000 {
                    h.drain(..10_000);
                }
                h.push(HistoryPoint { time, population: sim.population(), clades: sim.distinct_clades(), gas });
            }
        }

        let now = Instant::now();
        let since = (now - last_publish).as_secs_f64();
        if dirty && since >= 1.0 / PUBLISH_HZ {
            let dt = (now - rate_t).as_secs_f64();
            if dt >= 0.5 {
                stats.frames_per_second = rate_frames as f64 / dt;
                stats.ms_per_frame = if rate_frames > 0 { dt * 1e3 / rate_frames as f64 } else { 0.0 };
                rate_frames = 0;
                rate_t = now;
            }
            stats.frames = sim.frames();
            stats.population = sim.population();
            stats.organisms = sim.organism_count();
            (stats.width, stats.height) = sim.size();
            stats.scale = sim.scale();
            stats.threads = sim.threads();
            for g in 0..7 {
                stats.gas[g] = sim.gas(g);
            }
            stats.time = sim.time();
            stats.paused = paused;
            let c = sim.counters();
            stats.clades = c.distinctClades;
            stats.created = c.createdOrganisms;
            stats.births = c.birthSum;
            stats.deaths = c.deathSum;
            stats.infections = c.infectionsSum;
            stats.max_population = c.maxPopulation;
            stats.min_population = c.minPopulation;
            let mut instances = recycled.try_recv().unwrap_or_default();
            instances.clear();
            if render {
                build_instances(&sim, zoom, &prev, &mut next_prev, &mut instances);
                std::mem::swap(&mut prev, &mut next_prev);
            }
            let mut slot = out.lock().unwrap();
            // A frame the window has not taken yet: keep its messages and copy.
            if let Some(old) = slot.take() {
                let mut m = old.messages;
                m.append(&mut messages);
                messages = m;
                if copied.is_none() {
                    copied = old.copied;
                }
            }
            *slot = Some(Frame {
                instances,
                stats: stats.clone(),
                interval: since.min(0.25) as f32,
                has_geometry: render,
                selected: sim.selected_info(),
                history: history.clone(),
                messages: std::mem::take(&mut messages),
                copied: copied.take(),
            });
            drop(slot);
            last_publish = now;
            dirty = false;
        }
    }
}

#[inline]
fn rgba(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

struct SyncPtr<T>(*mut T);
unsafe impl<T> Sync for SyncPtr<T> {}
unsafe impl<T> Send for SyncPtr<T> {}

/// Builds the segments of the whole world: one instance per segment, or one short segment
/// (a dot) for an organism smaller than two pixels on screen.
fn build_instances(sim: &Sim, zoom: f32, prev: &[Prev], next_prev: &mut Vec<Prev>, out: &mut Vec<Instance>) {
    let orgs: Vec<JRef<Organism>> = sim.organisms();
    let n = orgs.len();
    let brown = rgba(Utils::ColorBROWN.0);
    // Number of instances of each organism, then where each one starts.
    let is_dot = |o: &Organism| (o.__super.width.max(o.__super.height) as f32) * zoom < 2.0;
    let count = |o: &JRef<Organism>| unsafe {
        let o = &*o.0;
        if is_dot(o) {
            1
        } else {
            (o._segments.max(0) as usize).min(o.__seg.len()).min(o.__shape.len())
        }
    };
    let mut offsets: Vec<usize> = Vec::with_capacity(n + 1);
    let mut total = 0usize;
    for o in &orgs {
        offsets.push(total);
        total += count(o);
    }
    offsets.push(total);
    out.resize(total, Instance::default());
    next_prev.clear();
    next_prev.resize(n, Prev { id: 0, x: 0.0, y: 0.0, theta: 0.0 });

    let dst = SyncPtr(out.as_mut_ptr());
    let fill = |k: usize, np: &mut Prev| unsafe {
        let dst = &dst;
        let o = &*orgs[k].0;
        let center = [o._centerX as f32, o._centerY as f32];
        *np = Prev { id: o._ID, x: center[0], y: center[1], theta: o._theta };
        // Where it was in the frame published before: a binary search in an array sorted
        // by ID (no hash map to build or rehash every frame).
        let (mut motion, mut turn) = ([0.0f32; 2], 0.0f32);
        if let Ok(i) = prev.binary_search_by_key(&o._ID, |p| p.id) {
            let p = &prev[i];
            let m = [center[0] - p.x, center[1] - p.y];
            if m[0].abs() < TELEPORT && m[1].abs() < TELEPORT {
                motion = m;
                turn = (o._theta - p.theta) as f32;
            }
        }
        let v = dst.0.add(offsets[k]);
        let whole = o._framesColor != 0;
        let dead = !o.alive && !o._haseyes;
        if is_dot(o) {
            let color = if whole {
                rgba(o._color.0)
            } else if dead || o.__shape.is_empty() {
                brown
            } else {
                rgba(o.__shape[0]._segColor.0)
            };
            // A short segment: with the line's square caps it is a dot of about two pixels.
            let p2 = [center[0] + 1.0 / zoom, center[1]];
            *v = Instance { p1: center, p2, center, motion, turn: 0.0, color };
            return;
        }
        let segs = offsets[k + 1] - offsets[k];
        for i in 0..segs {
            let g = &o.__seg[i];
            let color = if whole {
                // Shown in one colour for a few frames, except the eyes.
                if o._haseyes && o.__shape[i]._mphoto == -0.4 {
                    rgba(o.__shape[i]._segColor.0)
                } else {
                    rgba(o._color.0)
                }
            } else if dead {
                brown
            } else {
                rgba(o.__shape[i]._segColor.0)
            };
            *v.add(i) = Instance {
                p1: [g.x1 as f32 + center[0], g.y1 as f32 + center[1]],
                p2: [g.x2 as f32 + center[0], g.y2 as f32 + center[1]],
                center,
                motion,
                turn,
                color,
            };
        }
    };
    // Size-adaptive: spawning costs more than it saves for small worlds.
    if n <= 4096 {
        for (k, np) in next_prev.iter_mut().enumerate() {
            fill(k, np);
        }
    } else {
        next_prev.par_chunks_mut(2048).enumerate().for_each(|(c, nps)| {
            for (j, np) in nps.iter_mut().enumerate() {
                fill(c * 2048 + j, np);
            }
        });
    }
    next_prev.par_sort_unstable_by_key(|p| p.id);
}
