//! Safe facade over the world for the applications.
use crate::gen::{Organism, Utils};
use crate::rt::random::WORLD_RNG;
use crate::rt::JRef;
use crate::world::{self, World};

pub struct Sim {
    pub world: JRef<World>,
}

// The world is only ever used from one thread at a time (the simulation thread).
unsafe impl Send for Sim {}

/// World settings applied before `genesis` (the rest keep Java's defaults).
#[derive(Clone, Debug)]
pub struct Settings {
    pub width: i32,
    pub height: i32,
    /// Organisms to create. 0: Java's number for Java's world, scaled to this world's size.
    pub organisms: i32,
    pub seed: i64,
    pub threads: usize,
    /// Scale the starting settings to the world's size: Java's numbers are for a world of
    /// 7200 x 7200. A world k times that area starts with k times the organisms and k times
    /// the atmosphere, and the formulas that look at amounts of gas look at the amount per
    /// Java-sized world, so the chemistry an organism lives in is the same at any size.
    /// Off: Java's absolute numbers whatever the size (to compare with the Java program).
    pub scale_atmosphere: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { width: 7200, height: 7200, organisms: 0, seed: 0, threads: 1, scale_atmosphere: true }
    }
}

impl Settings {
    /// How many times Java's world this world is (1 with scaling off).
    pub fn scale(&self) -> f64 {
        if self.scale_atmosphere {
            (self.width as f64 * self.height as f64) / (7200.0 * 7200.0)
        } else {
            1.0
        }
    }
    /// The number of organisms `genesis` will try to create.
    pub fn organism_count(&self) -> i32 {
        if self.organisms > 0 {
            self.organisms
        } else {
            (unsafe { Utils::INITIAL_ORGANISMS } as f64 * self.scale()).round() as i32
        }
    }
}

impl Sim {
    /// Creates a world and populates it with random organisms.
    pub fn genesis(s: &Settings) -> Sim {
        unsafe {
            Utils::WORLD_WIDTH = s.width;
            Utils::WORLD_HEIGHT = s.height;
            WORLD_RNG.setSeed_j(s.seed);
            let world = World::new();
            (*world.0).executor.set_threads(s.threads);
            (*world.0).scale = s.scale();
            World::genesis(world, if s.organisms > 0 { Some(s.organisms) } else { None });
            Sim { world }
        }
    }

    /// ID of the organism whose bounding box contains the point, preferring a living one
    /// (Java's `findOrganismFromPosition`).
    pub fn organism_at(&self, x: i32, y: i32) -> Option<i32> {
        unsafe {
            let mut dead = None;
            for o in (*self.world.0)._organisms.iter() {
                if (*o.0).__super.contains_ii(x, y) {
                    if (*o.0).alive {
                        return Some((*o.0)._ID);
                    }
                    dead = Some((*o.0)._ID);
                }
            }
            dead
        }
    }

    /// Writes an organism's genetic code as a `.bgg` file (the Java program's XML format).
    /// `id`: None for the living organism with the lowest ID.
    pub fn export_organism(&self, id: Option<i32>, path: &std::path::Path) -> Result<(), String> {
        unsafe {
            let o = (*self.world.0)
                ._organisms
                .iter()
                .filter(|o| match id {
                    Some(id) => (*o.0)._ID == id,
                    None => (*o.0).alive,
                })
                .min_by_key(|o| (*o.0)._ID)
                .ok_or("no such organism")?;
            let text = crate::organism_file::write_genetic_code((*o.0)._geneticCode);
            std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
        }
    }

    /// Reads a `.bgg` file and puts a new organism with that genetic code at (x, y), like
    /// the Java program's import. Ok(false): there is no room for it there.
    pub fn import_organism(&mut self, path: &std::path::Path, x: i32, y: i32) -> Result<bool, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        unsafe {
            let code = crate::organism_file::parse_genetic_code(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let o = Organism::new_WG(self.world, code);
            if Organism::pasteOrganism(o, x, y) {
                World::addOrganism(self.world, o, JRef::null());
                Ok(true)
            } else {
                Ok(false)
            }
        }
    }

    /// Saves the world to a file (see `persist.rs`).
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        let tmp = path.with_extension("tmp");
        let res = (|| -> std::io::Result<()> {
            let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
            unsafe { crate::persist::save_world(self.world, &mut f)? };
            std::io::Write::flush(&mut f)?;
            drop(f);
            // Written completely before it replaces an older file of the same name.
            std::fs::rename(&tmp, path)
        })();
        res.map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("{}: {e}", path.display())
        })
    }

    unsafe fn read_world(path: &std::path::Path) -> Result<JRef<World>, String> {
        let saved_rng = WORLD_RNG;
        let res = (|| -> Result<JRef<World>, String> {
            let mut f = std::io::BufReader::new(std::fs::File::open(path).map_err(|e| e.to_string())?);
            crate::persist::load_world(&mut f)
        })();
        match res {
            Ok(world) => {
                Utils::WORLD_WIDTH = (*world.0)._width;
                Utils::WORLD_HEIGHT = (*world.0)._height;
                Ok(world)
            }
            Err(e) => {
                // A file that fails leaves the generator (and everything else) as it was.
                WORLD_RNG = saved_rng;
                Err(format!("{}: {e}", path.display()))
            }
        }
    }

    /// Loads a world file. Only one world can be alive at a time: with a world already in
    /// use, call `load_replace` on it instead.
    pub fn load(path: &std::path::Path, threads: usize) -> Result<Sim, String> {
        unsafe {
            let world = Self::read_world(path)?;
            (*world.0).executor.set_threads(threads);
            Ok(Sim { world })
        }
    }

    /// Replaces this world by the one in the file. If the file can't be read, this world
    /// stays as it is.
    pub fn load_replace(&mut self, path: &std::path::Path) -> Result<(), String> {
        unsafe {
            let threads = self.threads();
            let world = Self::read_world(path)?;
            (*world.0).executor.set_threads(threads);
            // The old world is dropped without collecting; its organisms are freed by the
            // new world's next collection.
            let old = std::mem::replace(&mut self.world, world);
            World::destroy_keeping_others(old);
            Ok(())
        }
    }

    pub fn set_threads(&mut self, n: usize) {
        unsafe { (*self.world.0).executor.set_threads(n) }
    }

    /// Runs one frame.
    pub fn step(&mut self) {
        unsafe { World::time(self.world) }
    }

    pub fn threads(&self) -> usize {
        unsafe { (*self.world.0).executor.threads() }
    }
    /// Time units (256 frames each) since genesis.
    pub fn time(&self) -> i64 {
        unsafe { (*self.world.0).worldStatistics.time }
    }
    pub fn population(&self) -> i32 {
        unsafe { (*self.world.0)._population }
    }
    /// The world's counters (births, deaths, records).
    pub fn counters(&self) -> &crate::stats::WorldStatistics {
        unsafe { &(*self.world.0).worldStatistics }
    }
    /// Distinct clades among the living organisms, as counted at the last time unit.
    pub fn distinct_clades(&self) -> i32 {
        unsafe { (*self.world.0).worldStatistics.distinctClades }
    }
    pub fn organism_count(&self) -> usize {
        unsafe { (*self.world.0)._organisms.len() }
    }
    /// How many times Java's world this world is (see `Settings::scale_atmosphere`).
    pub fn scale(&self) -> f64 {
        unsafe { (*self.world.0).scale }
    }
    pub fn gas(&self, g: usize) -> f64 {
        unsafe { (*self.world.0).gas[g] }
    }
    pub fn size(&self) -> (i32, i32) {
        unsafe { ((*self.world.0)._width, (*self.world.0)._height) }
    }
    pub fn frames(&self) -> u64 {
        unsafe { (*self.world.0).total_frames }
    }
    pub fn organisms(&self) -> Vec<JRef<Organism>> {
        unsafe { (*self.world.0)._organisms.iter().collect() }
    }

    /// Reads parameters from a `KEY=VALUE` file (the names of Java's `Utils` fields, as in
    /// the settings file of the other Rust port). Call it before `genesis`: the world size,
    /// organism count and initial CO2 of `Settings` are not overridden by `genesis_with_parameters`.
    /// Returns the keys that were not understood.
    pub fn load_parameters(path: &std::path::Path) -> Result<Vec<String>, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut unknown = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                if !unsafe { Utils::set_parameter(k.trim(), v.trim()) } {
                    unknown.push(k.trim().to_string());
                }
            }
        }
        Ok(unknown)
    }

    /// Sets the size parameters for the next `genesis_with_parameters`.
    pub fn set_size(width: i32, height: i32, organisms: i32) {
        unsafe {
            Utils::WORLD_WIDTH = width;
            Utils::WORLD_HEIGHT = height;
            Utils::INITIAL_ORGANISMS = organisms;
        }
    }

    /// Like `genesis`, but the world size, organism count and initial atmosphere come from
    /// the parameters as they are now (after `load_parameters`).
    pub fn genesis_with_parameters(seed: i64, threads: usize) -> Sim {
        unsafe {
            WORLD_RNG.setSeed_j(seed);
            let world = World::new();
            (*world.0).executor.set_threads(threads);
            World::genesis(world, None);
            Sim { world }
        }
    }

    /// Hash of organism and atmosphere state, the same as the Java benchmark's checksum:
    /// it diverges quickly if the simulation differs anywhere.
    pub fn checksum(&self) -> u64 {
        unsafe {
            let mut orgs: Vec<JRef<Organism>> = (*self.world.0)._organisms.iter().collect();
            orgs.sort_by_key(|o| (*o.0)._ID);
            let mut h: u64 = 17;
            let mut add = |v: u64| h = h.wrapping_mul(31).wrapping_add(v);
            for o in orgs {
                let o = &*o.0;
                add(o._ID as i64 as u64);
                add(o._dCenterX.to_bits());
                add(o._dCenterY.to_bits());
                add(o._theta.to_bits());
                add(o._energy.to_bits());
                add(o._growthRatio as i64 as u64);
            }
            add((*self.world.0).gas[world::O2].to_bits());
            add((*self.world.0).gas[world::CO2].to_bits());
            h
        }
    }

    /// Executor and GC statistics as text.
    pub fn profile(&self) -> String {
        use std::sync::atomic::Ordering;
        let (o, c, g) = crate::rt::gc::heap_sizes();
        format!(
            "{}gc: {:.1} ms total, {} objects freed, heap: {} organisms, {} genetic codes, {} genes\n{}",
            crate::prof::report(self.frames()),
            crate::rt::gc::GC_NANOS.load(Ordering::Relaxed) as f64 / 1e6,
            crate::rt::gc::GC_FREED.load(Ordering::Relaxed),
            o,
            c,
            g,
            unsafe { (*self.world.0).executor.profile() }
        )
    }
}

impl Drop for Sim {
    fn drop(&mut self) {
        unsafe { World::destroy(self.world) }
    }
}
