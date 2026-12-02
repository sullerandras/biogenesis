//! Code translated from the Java sources by tools/j2r (do not edit by hand),
//! plus `extra.rs`, the few methods written by hand.
pub mod extra;
pub mod gene;
pub mod genetic_code;
pub mod organism;
pub mod utils;

pub use gene::Gene;
pub use genetic_code::GeneticCode;
pub use organism::*;
pub use utils::Utils;
