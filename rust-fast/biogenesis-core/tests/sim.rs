//! Simulation tests. They share the process-wide world generator and GC heap, so they run
//! inside one test function, one world at a time.
use biogenesis_core::rt::JavaRandom;
use biogenesis_core::sim::{Settings, Sim};

#[test]
fn java_random_matches_java() {
    let mut r = JavaRandom::new(0);
    assert_eq!(r.nextInt_(), -1155484576);
    assert_eq!(r.nextInt_(), -723955400);
    let mut r = JavaRandom::new(0);
    assert_eq!(r.nextDouble_(), 0.730967787376657);
}

fn run(threads: usize, frames: u32) -> (u64, i32) {
    let s = Settings { width: 2400, height: 2400, organisms: 0, seed: 3, threads, scale_atmosphere: true };
    let mut sim = Sim::genesis(&s);
    for _ in 0..frames {
        sim.step();
    }
    (sim.checksum(), sim.population())
}

#[test]
fn worlds() {
    // The simulation's translated methods need a big stack.
    std::thread::Builder::new()
        .stack_size(biogenesis_core::parallel::STACK_SIZE)
        .spawn(|| {
            // Exact mode is reproducible.
            let a = run(1, 300);
            assert_eq!(a, run(1, 300));
            assert!(a.1 > 0);
            // Parallel mode: the same world for any thread count.
            let p2 = run(2, 300);
            assert_eq!(p2, run(5, 300));
            assert_eq!(p2, run(8, 300));
            files(1);
            files(4);
        })
        .unwrap()
        .join()
        .unwrap();
}

/// A saved world continues exactly like the world that was never saved, and organism
/// files survive a round trip.
fn files(threads: usize) {
    let dir = std::env::temp_dir().join(format!("biogenesis-test-{}-{threads}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let world_file = dir.join("w.bgrw");
    let s = Settings { width: 2400, height: 2400, organisms: 0, seed: 11, threads, scale_atmosphere: true };
    let mut sim = Sim::genesis(&s);
    for _ in 0..150 {
        sim.step();
    }
    sim.save(&world_file).unwrap();
    let at_save = sim.checksum();
    for _ in 0..150 {
        sim.step();
    }
    let straight = (sim.checksum(), sim.population(), sim.frames());

    // Replace the live world by the saved one (what the viewer does) and continue.
    sim.load_replace(&world_file).unwrap();
    assert_eq!(sim.checksum(), at_save);
    for _ in 0..150 {
        sim.step();
    }
    assert_eq!((sim.checksum(), sim.population(), sim.frames()), straight);

    // A damaged file is refused and leaves the world as it is.
    let bytes = std::fs::read(&world_file).unwrap();
    let cut = dir.join("cut.bgrw");
    std::fs::write(&cut, &bytes[..bytes.len() / 2]).unwrap();
    let before = sim.checksum();
    assert!(sim.load_replace(&cut).is_err());
    assert_eq!(sim.checksum(), before);
    for _ in 0..20 {
        sim.step();
    }

    // Organism files: export, import, export again gives the same text.
    let a = dir.join("a.bgg");
    sim.export_organism(None, &a).unwrap();
    let text = std::fs::read_to_string(&a).unwrap();
    let code = unsafe { biogenesis_core::organism_file::parse_genetic_code(&text).unwrap() };
    assert_eq!(unsafe { biogenesis_core::organism_file::write_genetic_code(code) }, text);
    let (w, h) = sim.size();
    let mut placed = false;
    for k in 0..200 {
        if sim.import_organism(&a, 50 + (k * 37) % (w - 100), 50 + (k * 91) % (h - 100)).unwrap() {
            placed = true;
            break;
        }
    }
    assert!(placed);
    for _ in 0..50 {
        sim.step();
    }
    drop(sim);

    // Loading with no world alive.
    let mut sim = Sim::load(&world_file, threads).unwrap();
    assert_eq!(sim.checksum(), at_save);
    for _ in 0..150 {
        sim.step();
    }
    assert_eq!((sim.checksum(), sim.population(), sim.frames()), straight);
    drop(sim);
    let _ = std::fs::remove_dir_all(&dir);
}
