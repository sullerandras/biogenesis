//! What the user interface does to a world, as in the Java program's menus and toolbars:
//! selecting an organism and acting on it, global actions, parameters.
//! Everything here must be called between frames, on the simulation thread.
use crate::gen::{GeneticCode, Organism, Utils};
use crate::rt::JRef;
use crate::sim::Sim;
use crate::world::{self, World};

/// What the information toolbar shows about the selected organism.
#[derive(Clone, Debug, Default)]
pub struct OrganismInfo {
    pub id: i32,
    pub parent_id: i32,
    pub alive: bool,
    pub generation: i32,
    /// In time units (256 frames).
    pub age: i32,
    pub max_age: i32,
    pub energy: f64,
    pub reproduce_energy: i32,
    pub mass: f64,
    pub children: i32,
    pub kills: i32,
    pub infected: i32,
    pub symmetry: i32,
    pub genes: i32,
    pub mutation_rate: i32,
    pub clone_rate: i32,
    pub clade: String,
    pub x: f64,
    pub y: f64,
    pub width: i32,
    pub height: i32,
    pub has_virus: bool,
}

impl Sim {
    unsafe fn selected(&self) -> Option<JRef<Organism>> {
        let o = (*self.world.0).selected;
        if o.is_null() {
            None
        } else {
            Some(o)
        }
    }

    /// Selects the organism at a point of the world (None: nothing there, selection cleared).
    pub fn select_at(&mut self, x: i32, y: i32) -> Option<i32> {
        unsafe {
            let id = self.organism_at(x, y);
            let w = &mut *self.world.0;
            w.selected = match id {
                Some(id) => w._organisms.iter().find(|o| (*o.0)._ID == id).unwrap_or(JRef::null()),
                None => JRef::null(),
            };
            id
        }
    }

    pub fn deselect(&mut self) {
        unsafe { (*self.world.0).selected = JRef::null() }
    }

    pub fn selected_info(&self) -> Option<OrganismInfo> {
        unsafe {
            let o = &*self.selected()?.0;
            let code = o._geneticCode;
            let c = if code.is_null() { None } else { Some(&*code.0) };
            Some(OrganismInfo {
                id: o._ID,
                parent_id: o._parentID,
                alive: o.alive,
                generation: c.map_or(0, |c| c._generation),
                age: o._age >> 8,
                max_age: o._max_age,
                energy: o._energy,
                reproduce_energy: o._reproduceEnergy,
                mass: o._mass,
                children: o._nTotalChildren,
                kills: o._nTotalKills,
                infected: o._nTotalInfected,
                symmetry: o._symmetry,
                genes: c.map_or(0, |c| c._genes.len() as i32),
                mutation_rate: c.map_or(0, |c| c._mutationrate),
                clone_rate: c.map_or(0, |c| c._clonerate),
                clade: c.map_or(String::new(), |c| c._cladeID.display().to_string()),
                x: o._dCenterX,
                y: o._dCenterY,
                width: o.__super.width,
                height: o.__super.height,
                has_virus: !o._infectedGeneticCode.is_null(),
            })
        }
    }

    /// Java's Feed: 10 units of CO2 from the atmosphere become energy of the organism.
    pub fn feed(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| (*o.0).alive) {
                (*o.0)._energy += World::convertCO2ToO2(self.world, 10.0);
            }
        }
    }
    /// Java's Weaken: the organism loses half its energy.
    pub fn weaken(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| (*o.0).alive) {
                Organism::useBreathing(o, (*o.0)._energy / 2.0);
            }
        }
    }
    pub fn kill(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| (*o.0).alive) {
                Organism::die(o, JRef::null());
            }
        }
    }
    /// Java's Force reproduction.
    pub fn reproduce(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| (*o.0).alive) {
                Organism::reproduce(o);
            }
        }
    }
    pub fn rejuvenate(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| (*o.0).alive) {
                (*o.0)._age = 0;
            }
        }
    }
    /// Java's Disperse: a corpse returns its matter to the atmosphere.
    pub fn disperse(&mut self) {
        unsafe {
            if let Some(o) = self.selected().filter(|o| !(*o.0).alive) {
                Organism::useBreathing(o, (*o.0)._energy);
                Organism::useNitrogen(o, (*o.0)._nitrogenStored);
            }
        }
    }
    /// Java's Revive: a corpse lives again, as a newborn with its genetic code's colours.
    pub fn revive(&mut self) {
        unsafe {
            let Some(o) = self.selected().filter(|o| !(*o.0).alive) else { return };
            let b = &mut *o.0;
            let code = &*b._geneticCode.p();
            let n = code._genes.len();
            for i in 0..(b._segments.max(0) as usize).min(b.__shape.len()) {
                b.__shape[i]._segColor = (*code._genes[i % n].p())._color;
            }
            b.active = true;
            b.alive = true;
            b.hasMoved = true;
            b._age = 0;
            b._timeToReproduce = 0;
            b._max_age = Utils::MAX_AGE + (b._segments as f64 / Utils::AGE_DIVISOR as f64) as i32;
            b._reproduceEnergy = 40 + 3 * b._segments;
            b._isaplant = false;
            b._isaconsumer = false;
            b._isafungus = false;
            b._isenhanced = false;
            b._isakiller = false;
            b._isgray = false;
            b._isprotective = false;
            b._isreproductive = false;
            b._isinfectious = false;
            b._iscoral = false;
            b._isauburn = false;
            b._isblond = false;
            b._issilver = false;
            b._segmentpretoucheffects = 0;
            b._transfersenergy = false;
            b._lengthfriend = -1;
            b._thetafriend = -1;
            b._lavender = 0;
            b._isonlyc4 = 0;
            b._jadefactor = 0;
            b._skyversion = 0;
            b._fallowversion = 0;
            b._plagueversion = 0;
            b._reproducelate = 0;
            b._sporetime = 0;
            b._sporeversion = 0;
            b._candodge = false;
            b._dodge = false;
            b._hasdodged = true;
            b._isfrozen = false;
            b._allfrozen = false;
            b._isinjured = false;
            Organism::symmetric(o);
            Organism::segmentsCreateEffects(o, true);
            World::increasePopulation(self.world);
        }
    }

    /// The selected organism's genetic code as text (the `.bgg` format), for Copy.
    pub fn copy_selected(&self) -> Option<String> {
        unsafe {
            let o = self.selected().filter(|o| (*o.0).alive)?;
            Some(crate::organism_file::write_genetic_code((*o.0)._geneticCode))
        }
    }

    /// Paste: a new organism with the genetic code in `text` at (x, y). Ok(false): no room.
    pub fn paste(&mut self, text: &str, x: i32, y: i32) -> Result<bool, String> {
        unsafe {
            let code = crate::organism_file::parse_genetic_code(text)?;
            Ok(self.place(code, x, y))
        }
    }

    /// Java's "create random organism here".
    pub fn create_random(&mut self, x: i32, y: i32) -> bool {
        unsafe {
            let code = GeneticCode::new_();
            self.place(code, x, y)
        }
    }

    unsafe fn place(&mut self, code: JRef<GeneticCode>, x: i32, y: i32) -> bool {
        let o = Organism::new_WG(self.world, code);
        if Organism::pasteOrganism(o, x, y) {
            World::addOrganism(self.world, o, JRef::null());
            true
        } else {
            false
        }
    }

    pub fn kill_all(&mut self) {
        unsafe { World::killAll(self.world) }
    }
    pub fn disperse_all(&mut self) {
        unsafe { World::disperseAll(self.world) }
    }

    /// Java's Increase/Decrease actions: 1000 units of a gas (per Java-sized world).
    pub fn change_gas(&mut self, gas: usize, increase: bool) {
        unsafe {
            let w = &mut *self.world.0;
            let amount = 1000.0 * w.scale;
            if increase {
                w.gas[gas] += amount;
            } else {
                w.gas[gas] -= amount.min(w.gas[gas]);
            }
        }
    }

    /// The parameters (Java's preferences): name and type ("i32", "f64", "bool").
    pub fn parameters() -> &'static [(&'static str, &'static str)] {
        Utils::PARAMETERS
    }
    pub fn parameter(name: &str) -> Option<String> {
        unsafe { Utils::get_parameter(name) }
    }
    /// Changes a parameter. World size and initial values apply to the next new world.
    pub fn set_parameter(name: &str, value: &str) -> bool {
        unsafe { Utils::set_parameter(name, value) }
    }

    /// Position of the selected organism (for tracking it with the camera).
    pub fn selected_position(&self) -> Option<(f64, f64)> {
        unsafe { self.selected().map(|o| ((*o.0)._dCenterX, (*o.0)._dCenterY)) }
    }
}

pub const GAS_NAMES: [&str; world::NGAS] = ["O2", "CO2", "CH4", "CO", "Detritus", "N2", "NH3"];
