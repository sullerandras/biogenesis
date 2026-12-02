//! `java.util.HashSet<Organism>` with Java's exact iteration order.
//!
//! The Java program keeps the world's organisms in a `HashSet` and moves them in the set's
//! iteration order, so the order decides the results. This reproduces `java.util.HashMap`:
//! table of power-of-two size starting at 16, bucket index `(n-1) & (h ^ h>>>16)` with
//! `h = Organism.hashCode() = _ID`, entries of a bucket in insertion order, resize by
//! doubling when size exceeds 0.75 * capacity (which keeps the order inside buckets).
//!
//! Organism IDs are consecutive integers, so nearly every bucket holds zero or one
//! organism: a bucket stores its first entry inline (24 bytes per bucket, no pointer to
//! follow), and listing all organisms is one linear walk over the table.
//!
//! Java turns a bucket into a red-black tree when it holds 8 or more entries (and the table
//! has at least 64 buckets), which can change the order inside that bucket. With
//! consecutive IDs this practically never happens; `treeified()` reports if it would have.
use crate::gen::Organism;
use crate::rt::JRef;

type Entry = (i32, JRef<Organism>);

#[derive(Clone)]
struct Bin {
    /// First entry (null organism = empty bucket).
    first: Entry,
    /// The other entries, in insertion order.
    more: Option<Box<Vec<Entry>>>,
}

const EMPTY: Bin = Bin { first: (0, JRef::NULL), more: None };

impl Bin {
    #[inline(always)]
    fn len(&self) -> usize {
        if self.first.1.is_null() {
            0
        } else {
            1 + self.more.as_ref().map_or(0, |m| m.len())
        }
    }
    #[inline(always)]
    fn contains(&self, id: i32) -> bool {
        !self.first.1.is_null()
            && (self.first.0 == id || self.more.as_ref().is_some_and(|m| m.iter().any(|e| e.0 == id)))
    }
    #[inline(always)]
    fn push(&mut self, e: Entry) {
        if self.first.1.is_null() {
            self.first = e;
        } else {
            self.more.get_or_insert_with(Default::default).push(e);
        }
    }
    fn remove(&mut self, id: i32) -> bool {
        if self.first.1.is_null() {
            return false;
        }
        if self.first.0 == id {
            match self.more.as_mut() {
                Some(m) if !m.is_empty() => self.first = m.remove(0),
                _ => self.first = (0, JRef::NULL),
            }
            return true;
        }
        if let Some(m) = self.more.as_mut() {
            if let Some(i) = m.iter().position(|e| e.0 == id) {
                m.remove(i);
                return true;
            }
        }
        false
    }
    #[inline(always)]
    fn for_each(&self, mut f: impl FnMut(Entry)) {
        if !self.first.1.is_null() {
            f(self.first);
            if let Some(m) = &self.more {
                for e in m.iter() {
                    f(*e);
                }
            }
        }
    }
}

pub struct JavaHashSet {
    table: Vec<Bin>,
    size: usize,
    threshold: usize,
    long_bins: u64,
}

#[inline(always)]
fn spread(h: i32) -> u32 {
    let h = h as u32;
    h ^ (h >> 16)
}

impl Default for JavaHashSet {
    fn default() -> Self {
        Self::new()
    }
}

impl JavaHashSet {
    pub fn new() -> JavaHashSet {
        JavaHashSet { table: Vec::new(), size: 0, threshold: 0, long_bins: 0 }
    }
    /// An empty set whose table already has `capacity` buckets (0 or a power of two), as a
    /// Java set that once held more organisms has.
    pub fn with_table(capacity: usize) -> JavaHashSet {
        JavaHashSet { table: vec![EMPTY; capacity], size: 0, threshold: capacity / 4 * 3, long_bins: 0 }
    }
    /// Number of buckets of the table.
    pub fn capacity(&self) -> usize {
        self.table.len()
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.size
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    /// How many times a bucket reached Java's treeify threshold (see the module comment).
    pub fn treeified(&self) -> u64 {
        self.long_bins
    }

    fn resize(&mut self) {
        let old_cap = self.table.len();
        if old_cap == 0 {
            self.table = vec![EMPTY; 16];
            self.threshold = 12;
            return;
        }
        let new_cap = old_cap * 2;
        let mut new_table = vec![EMPTY; new_cap];
        for (j, bin) in std::mem::take(&mut self.table).into_iter().enumerate() {
            // Java splits each bucket into a "lo" and a "hi" list, both in the old order.
            bin.for_each(|e| {
                if spread(e.0) as usize & old_cap == 0 {
                    new_table[j].push(e);
                } else {
                    new_table[j + old_cap].push(e);
                }
            });
        }
        self.table = new_table;
        self.threshold = new_cap / 4 * 3;
    }

    /// `HashSet.add`: false if an organism with the same ID is already in the set.
    pub unsafe fn add(&mut self, o: JRef<Organism>) -> bool {
        let id = (*o.p())._ID;
        if self.table.is_empty() {
            self.resize();
        }
        let n = self.table.len();
        let bin = &mut self.table[(n - 1) & spread(id) as usize];
        if bin.contains(id) {
            return false;
        }
        bin.push((id, o));
        if n >= 64 && bin.len() >= 8 {
            self.long_bins += 1;
        }
        self.size += 1;
        if self.size > self.threshold {
            self.resize();
        }
        true
    }

    /// `HashSet.remove`.
    pub unsafe fn remove(&mut self, o: JRef<Organism>) -> bool {
        if self.table.is_empty() {
            return false;
        }
        let id = (*o.p())._ID;
        let n = self.table.len();
        if self.table[(n - 1) & spread(id) as usize].remove(id) {
            self.size -= 1;
            true
        } else {
            false
        }
    }

    /// `HashSet.clear`: Java keeps the table's capacity.
    pub fn clear(&mut self) {
        for b in self.table.iter_mut() {
            *b = EMPTY;
        }
        self.size = 0;
    }

    /// The organisms in Java's iteration order.
    pub fn iter(&self) -> impl Iterator<Item = JRef<Organism>> + '_ {
        self.table.iter().filter(|b| !b.first.1.is_null()).flat_map(|b| {
            std::iter::once(b.first.1).chain(b.more.iter().flat_map(|m| m.iter().map(|e| e.1)))
        })
    }

    /// `toArray()`, into a reused vector.
    pub fn to_vec(&self, out: &mut Vec<JRef<Organism>>) {
        out.clear();
        // One slot of slack: the loop writes every bucket's first entry, used or not, and
        // only moves on when it was used (about half the buckets are empty, which a
        // branch would mispredict all the time).
        out.reserve(self.size + 1);
        unsafe {
            let p = out.as_mut_ptr();
            let mut k = 0usize;
            for b in &self.table {
                debug_assert!(k <= self.size);
                *p.add(k) = b.first.1;
                k += !b.first.1.is_null() as usize;
                if let Some(m) = &b.more {
                    for e in m.iter() {
                        *p.add(k) = e.1;
                        k += 1;
                    }
                }
            }
            debug_assert_eq!(k, self.size);
            out.set_len(k);
        }
    }
}
