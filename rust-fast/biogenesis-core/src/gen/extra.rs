//! The few methods of the translated classes that are written by hand: `clone()`
//! (Java's `Object.clone` copies all fields) and what the user interface needs.
use super::{Gene, GeneticCode};
use crate::rt::{GcHeader, JRef};

impl Gene {
    /// `Gene.clone()`: an exact copy of this gene.
    pub unsafe fn clone(this: JRef<Gene>) -> JRef<Gene> {
        let mut copy: Gene = std::ptr::read(this.p());
        std::ptr::write(&mut copy.__gc, GcHeader::new());
        JRef::alloc(copy)
    }
}

impl GeneticCode {
    /// `GeneticCode.clone()`: a copy with its own copies of the genes.
    pub unsafe fn clone(this: JRef<GeneticCode>) -> JRef<GeneticCode> {
        let src = &*this.p();
        let mut copy = GeneticCode::__default();
        // Field-by-field copy: `ptr::read` would alias the Vec and the String.
        let genes: Vec<JRef<Gene>> = src._genes.iter().map(|g| Gene::clone(*g)).collect();
        let clade = src._cladeID.clone();
        std::ptr::copy_nonoverlapping(src as *const GeneticCode, &mut copy as *mut GeneticCode, 1);
        std::ptr::write(&mut copy._genes, genes);
        std::ptr::write(&mut copy._cladeID, clade);
        std::ptr::write(&mut copy.__gc, GcHeader::new());
        JRef::alloc(copy)
    }
}
