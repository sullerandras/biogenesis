//! Biogenesis (Color Mod) simulation core.
//!
//! * `gen/`: the Java simulation classes (Organism, GeneticCode, Gene, Utils) translated
//!   to Rust by `tools/j2r`.
//! * `rt/`: the hand-written runtime that makes the translated code behave exactly like
//!   Java (handles and GC, `java.util.Random`, fdlibm, AWT geometry, strings, colours).
//! * `world.rs`: the world (atmosphere, organism set, collision grid, one frame).
//! * `parallel.rs`: the deterministic parallel executor.
//! * `sim.rs`: the safe facade the applications use.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, static_mut_refs)]

pub mod gen;
pub mod grid;
pub mod java_hash_set;
pub mod organism_file;
pub mod parallel;
pub mod persist;
pub mod prof;
pub mod rt;
pub mod sim;
pub mod stats;
pub mod tools;
pub mod world;
