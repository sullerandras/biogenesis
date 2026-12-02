//! Mark-and-sweep garbage collector for the Java objects (organisms, genetic codes, genes).
//!
//! It runs between frames, when no simulation code is running, so marking needs no
//! synchronization with the simulation and copying a `JRef` is free (no reference counts,
//! which would have to be atomic once several threads move organisms).
//!
//! Marks are epoch stamps: an object is marked when its stamp equals the current run's
//! epoch, so marks never have to be cleared.
use crate::gen::{Gene, GeneticCode, Organism};
use crate::rt::JRef;
use rayon::prelude::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;

pub struct GcHeader {
    mark: AtomicU32,
}
impl GcHeader {
    #[inline(always)]
    pub const fn new() -> GcHeader {
        GcHeader { mark: AtomicU32::new(0) }
    }
}

static EPOCH: AtomicU32 = AtomicU32::new(0);
/// Nanoseconds spent collecting, and objects freed (for the profile output).
pub static GC_NANOS: AtomicU64 = AtomicU64::new(0);
pub static GC_FREED: AtomicU64 = AtomicU64::new(0);

struct SendPtr<T>(*mut T);
unsafe impl<T> Send for SendPtr<T> {}
unsafe impl<T> Sync for SendPtr<T> {}
impl<T> Clone for SendPtr<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SendPtr<T> {}

/// All objects of one class: `old` survived a collection, `young` were allocated since.
pub struct Heap<T> {
    old: Mutex<Vec<SendPtr<T>>>,
    young: Mutex<Vec<SendPtr<T>>>,
}
impl<T> Heap<T> {
    const fn new() -> Heap<T> {
        Heap { old: Mutex::new(Vec::new()), young: Mutex::new(Vec::new()) }
    }
}

static ORGANISMS: Heap<Organism> = Heap::new();
static CODES: Heap<GeneticCode> = Heap::new();
static GENES: Heap<Gene> = Heap::new();

/// Allocations are buffered per thread so that worker threads don't share a lock.
const BUF: usize = 256;
thread_local! {
    static YOUNG_ORG: RefCell<Vec<SendPtr<Organism>>> = const { RefCell::new(Vec::new()) };
    static YOUNG_CODE: RefCell<Vec<SendPtr<GeneticCode>>> = const { RefCell::new(Vec::new()) };
    static YOUNG_GENE: RefCell<Vec<SendPtr<Gene>>> = const { RefCell::new(Vec::new()) };
}

pub trait GcObj: Sized + 'static {
    fn header(&self) -> &GcHeader;
    #[doc(hidden)]
    fn push_young(p: *mut Self);
}

macro_rules! gc_class {
    ($t:ty, $tls:ident, $heap:ident) => {
        impl GcObj for $t {
            #[inline(always)]
            fn header(&self) -> &GcHeader {
                &self.__gc
            }
            #[inline]
            fn push_young(p: *mut Self) {
                $tls.with(|b| {
                    let mut b = b.borrow_mut();
                    b.push(SendPtr(p));
                    if b.len() >= BUF {
                        $heap.young.lock().unwrap().append(&mut b);
                    }
                })
            }
        }
    };
}
gc_class!(Organism, YOUNG_ORG, ORGANISMS);
gc_class!(GeneticCode, YOUNG_CODE, CODES);
gc_class!(Gene, YOUNG_GENE, GENES);

#[inline]
pub fn register<T: GcObj>(p: *mut T) {
    T::push_young(p);
}

/// Moves this thread's allocation buffers to the shared lists.
pub fn flush_thread() {
    YOUNG_ORG.with(|b| ORGANISMS.young.lock().unwrap().append(&mut b.borrow_mut()));
    YOUNG_CODE.with(|b| CODES.young.lock().unwrap().append(&mut b.borrow_mut()));
    YOUNG_GENE.with(|b| GENES.young.lock().unwrap().append(&mut b.borrow_mut()));
}

#[inline(always)]
fn mark<T: GcObj>(r: JRef<T>, epoch: u32) -> bool {
    // true if it was not marked yet
    unsafe { (*r.0).header().mark.swap(epoch, Ordering::Relaxed) != epoch }
}

unsafe fn mark_code(c: JRef<GeneticCode>, epoch: u32) {
    if c.is_null() || !mark(c, epoch) {
        return;
    }
    for g in (*c.0)._genes.iter() {
        if !g.is_null() {
            mark(*g, epoch);
        }
    }
}

unsafe fn mark_organism(o: JRef<Organism>, epoch: u32) {
    if o.is_null() || !mark(o, epoch) {
        return;
    }
    mark_code((*o.0)._geneticCode, epoch);
    mark_code((*o.0)._infectedGeneticCode, epoch);
    mark_code((*o.0)._savedGeneticCode, epoch);
}

fn sweep<T: GcObj + Send>(heap: &Heap<T>, epoch: u32) -> usize {
    let mut old = heap.old.lock().unwrap();
    old.append(&mut heap.young.lock().unwrap());
    let before = old.len();
    old.retain(|p| {
        let dead = unsafe { (*p.0).header().mark.load(Ordering::Relaxed) != epoch };
        if dead {
            unsafe { drop(Box::from_raw(p.0)) };
        }
        !dead
    });
    before - old.len()
}

fn sweep_parallel<T: GcObj + Send>(heap: &Heap<T>, epoch: u32) -> usize {
    let mut old = heap.old.lock().unwrap();
    old.append(&mut heap.young.lock().unwrap());
    let before = old.len();
    if before < 16384 {
        old.retain(|p| {
            let dead = unsafe { (*p.0).header().mark.load(Ordering::Relaxed) != epoch };
            if dead {
                unsafe { drop(Box::from_raw(p.0)) };
            }
            !dead
        });
        return before - old.len();
    }
    // Free dead objects in parallel chunks; each chunk compacts its live pointers.
    let live: Vec<Vec<SendPtr<T>>> = old
        .par_chunks(8192)
        .map(|c| {
            let mut keep = Vec::with_capacity(c.len());
            for p in c {
                let dead = unsafe { (*p.0).header().mark.load(Ordering::Relaxed) != epoch };
                if dead {
                    unsafe { drop(Box::from_raw(p.0)) };
                } else {
                    keep.push(*p);
                }
            }
            keep
        })
        .collect();
    old.clear();
    for mut v in live {
        old.append(&mut v);
    }
    before - old.len()
}

/// Frees every object that can't be reached from `roots` (the world's organisms) or
/// `extra` (organisms held by the user interface). Must be called while no simulation
/// code runs. `pool` is the simulation's thread pool, if any: its threads' allocation
/// buffers are flushed and the phases run on it.
pub unsafe fn collect(roots: &[JRef<Organism>], extra: &[JRef<Organism>], pool: Option<&rayon::ThreadPool>) {
    let t0 = std::time::Instant::now();
    flush_thread();
    if let Some(pool) = pool {
        pool.broadcast(|_| flush_thread());
    }
    let epoch = EPOCH.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let freed;
    match pool {
        Some(pool) if roots.len() > 4096 => {
            freed = pool.install(|| {
                roots.par_chunks(1024).for_each(|c| {
                    for o in c {
                        mark_organism(*o, epoch);
                    }
                });
                for o in extra {
                    mark_organism(*o, epoch);
                }
                let (a, (b, c)) = rayon::join(
                    || sweep_parallel(&ORGANISMS, epoch),
                    || rayon::join(|| sweep_parallel(&CODES, epoch), || sweep_parallel(&GENES, epoch)),
                );
                a + b + c
            });
        }
        _ => {
            for o in roots {
                mark_organism(*o, epoch);
            }
            for o in extra {
                mark_organism(*o, epoch);
            }
            freed = sweep(&ORGANISMS, epoch) + sweep(&CODES, epoch) + sweep(&GENES, epoch);
        }
    }
    GC_FREED.fetch_add(freed as u64, Ordering::Relaxed);
    GC_NANOS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
}

/// Number of live objects per class (organisms, genetic codes, genes), for diagnostics.
pub fn heap_sizes() -> (usize, usize, usize) {
    fn n<T>(h: &Heap<T>) -> usize {
        h.old.lock().unwrap().len() + h.young.lock().unwrap().len()
    }
    (n(&ORGANISMS), n(&CODES), n(&GENES))
}
