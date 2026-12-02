//! Headless benchmark: creates a world from a seed, runs it for a number of frames and
//! prints the time per frame and a checksum of the final world state.
//!
//! With `--threads 1` the checksum equals the Java program's for the same seed and settings
//! (see tools/compare.sh). With more threads it is the same for any thread count.
use biogenesis_core::sim::{Settings, Sim};
use std::time::Instant;

fn main() {
    let mut s = Settings::default();
    let mut frames = 1000u64;
    let mut quiet = false;
    let mut profile = false;
    let mut trace = false;
    let mut load: Option<String> = None;
    let mut save: Option<String> = None;
    let mut import: Option<String> = None;
    let mut parameters: Option<String> = None;
    let mut size_given = false;
    let mut atmosphere = false;
    let mut export: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().unwrap_or_else(|| usage());
        match a.as_str() {
            "--frames" => frames = val().parse().unwrap_or_else(|_| usage()),
            "--seed" => s.seed = val().parse().unwrap_or_else(|_| usage()),
            "--threads" => s.threads = val().parse().unwrap_or_else(|_| usage()),
            "--width" => {
                s.width = val().parse().unwrap_or_else(|_| usage());
                size_given = true
            }
            "--height" => s.height = val().parse().unwrap_or_else(|_| usage()),
            "--organisms" => s.organisms = val().parse().unwrap_or_else(|_| usage()),
            "--scale-atmosphere" => s.scale_atmosphere = true,
            "--no-scale" => s.scale_atmosphere = false,
            "--quiet" => quiet = true,
            "--profile" => profile = true,
            "--trace" => trace = true,
            "--load" => load = Some(val()),
            "--save" => save = Some(val()),
            "--import" => import = Some(val()),
            "--parameters" => parameters = Some(val()),
            "--atmosphere" => atmosphere = true,
            "--export" => export = Some(val()),
            _ => usage(),
        }
    }
    let t0 = Instant::now();
    let mut sim = match &load {
        Some(path) => match Sim::load(std::path::Path::new(path), s.threads) {
            Ok(sim) => {
                let (w, h) = sim.size();
                println!("loaded {path}: {w}x{h}, population {}, frame {}", sim.population(), sim.frames());
                sim
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        },
        None => {
            let sim = match &parameters {
                // A parameter file (the other Rust port's settings.txt): everything comes
                // from it; --width/--height/--organisms override the size.
                Some(path) => {
                    match Sim::load_parameters(std::path::Path::new(path)) {
                        Ok(unknown) => println!("parameters from {path} ({} keys not used)", unknown.len()),
                        Err(e) => {
                            eprintln!("{e}");
                            std::process::exit(1)
                        }
                    }
                    if size_given {
                        Sim::set_size(s.width, s.height, s.organisms);
                    }
                    let sim = Sim::genesis_with_parameters(s.seed, s.threads);
                    (s.width, s.height) = sim.size();
                    sim
                }
                None => Sim::genesis(&s),
            };
            println!(
                "genesis {}x{}, population {}, threads {}, seed {} ({} ms)",
                s.width,
                s.height,
                sim.population(),
                s.threads,
                s.seed,
                t0.elapsed().as_millis()
            );
            sim
        }
    };
    if let Some(path) = &import {
        // In the middle of the world.
        let (w, h) = sim.size();
        match sim.import_organism(std::path::Path::new(path), w / 2, h / 2) {
            Ok(true) => println!("imported {path}"),
            Ok(false) => println!("no room to import {path}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
    }
    if trace {
        println!("frame 0 checksum {:x}", sim.checksum());
    }
    let start = Instant::now();
    let mut lap = start;
    for f in 1..=frames {
        sim.step();
        if trace {
            println!("frame {} checksum {:x}", f, sim.checksum());
        }
        if atmosphere {
            println!(
                "frame {} population {} O2 {:.1} CO2 {:.1} CH4 {:.1}",
                f,
                sim.population(),
                sim.gas(0),
                sim.gas(1),
                sim.gas(2)
            );
        }
        if !quiet && (f % 100 == 0 || f == frames) {
            let now = Instant::now();
            let lap_frames = if f % 100 == 0 { 100 } else { f % 100 };
            println!(
                "frame {}, population {}, {:.2} ms/frame",
                f,
                sim.population(),
                (now - lap).as_secs_f64() * 1e3 / lap_frames as f64
            );
            lap = now;
        }
    }
    let total = start.elapsed().as_secs_f64() * 1e3;
    println!(
        "total {:.0} ms, {:.3} ms/frame, population {}, checksum {:x}",
        total,
        total / frames as f64,
        sim.population(),
        sim.checksum()
    );
    if profile {
        print!("{}", sim.profile());
    }
    if let Some(path) = &export {
        match sim.export_organism(None, std::path::Path::new(path)) {
            Ok(()) => println!("exported {path}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
    }
    if let Some(path) = &save {
        match sim.save(std::path::Path::new(path)) {
            Ok(()) => println!("saved {path}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
    }
}

fn usage() -> ! {
    eprintln!(
        "usage: biogenesis-bench [--frames N] [--seed S] [--threads T] [--width W] [--height H] \
         [--organisms N] [--no-scale] [--load FILE] [--save FILE] [--import FILE.bgg] [--export FILE.bgg] [--parameters FILE] [--atmosphere] [--quiet] [--profile] [--trace]"
    );
    std::process::exit(2)
}
