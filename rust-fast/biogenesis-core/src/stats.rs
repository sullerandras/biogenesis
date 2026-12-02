//! World statistics: the counters of Java's `WorldStatistics` that the simulation and the
//! user interface use (the history lists for the Java statistics window are not kept).
#[derive(Clone, Debug, Default)]
pub struct WorldStatistics {
    /// Time units: one per 256 frames. The simulation reads this (`World.getTime()`).
    pub time: i64,
    pub maxPopulation: i32,
    pub maxPopulationTime: i64,
    pub minPopulation: i32,
    pub minPopulationTime: i64,
    pub createdOrganisms: i64,
    pub birthSum: i64,
    pub birthLastTime: i64,
    pub deathSum: i64,
    pub deathLastTime: i64,
    pub infectionsSum: i64,
    pub beingMostChildrenNumber: i32,
    pub beingMostChildrenTime: i64,
    pub beingMostKillsNumber: i32,
    pub beingMostKillsTime: i64,
    pub beingMostInfectionsNumber: i32,
    pub beingMostInfectionsTime: i64,
    pub distinctClades: i32,
}

impl WorldStatistics {
    pub fn new() -> WorldStatistics {
        WorldStatistics { minPopulation: i32::MAX, ..Default::default() }
    }
    #[inline]
    pub fn eventPopulationIncrease(&mut self, newPopulation: i32) {
        if newPopulation > self.maxPopulation && self.time >= 10 {
            self.maxPopulation = newPopulation;
            self.maxPopulationTime = self.time;
        }
    }
    #[inline]
    pub fn eventPopulationDecrease(&mut self, newPopulation: i32) {
        if newPopulation < self.minPopulation && self.time >= 10 {
            self.minPopulation = newPopulation;
            self.minPopulationTime = self.time;
        }
    }
    #[inline]
    pub fn eventOrganismCreated(&mut self) {
        self.createdOrganisms += 1;
    }
    #[inline]
    pub fn eventOrganismBorn(&mut self, parentChildren: i32) {
        if parentChildren > self.beingMostChildrenNumber {
            self.beingMostChildrenNumber = parentChildren;
            self.beingMostChildrenTime = self.time;
        }
        self.birthSum += 1;
        self.birthLastTime += 1;
    }
    #[inline]
    pub fn eventOrganismDie(&mut self, killerKills: Option<i32>) {
        if let Some(k) = killerKills {
            if k > self.beingMostKillsNumber {
                self.beingMostKillsNumber = k;
                self.beingMostKillsTime = self.time;
            }
        }
        self.deathSum += 1;
        self.deathLastTime += 1;
    }
    #[inline]
    pub fn eventOrganismInfects(&mut self, infectorInfected: Option<i32>) {
        if let Some(k) = infectorInfected {
            if k > self.beingMostInfectionsNumber {
                self.beingMostInfectionsNumber = k;
                self.beingMostInfectionsTime = self.time;
            }
        }
        self.infectionsSum += 1;
    }
    pub fn eventTime(&mut self, distinctClades: i32) {
        self.time += 1;
        self.deathLastTime = 0;
        self.birthLastTime = 0;
        self.distinctClades = distinctClades;
    }
}
