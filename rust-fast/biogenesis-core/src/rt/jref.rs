//! Java object references as nullable handles.
//!
//! A `JRef<T>` is a raw pointer to an object on the GC heap (see `gc.rs`). Copying one costs
//! nothing: there is no reference count. Objects nobody can reach any more are freed by the
//! mark-and-sweep collector that runs between frames.
use super::gc::{self, GcObj};

#[repr(transparent)]
pub struct JRef<T>(pub *mut T);

impl<T> Clone for JRef<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for JRef<T> {}
impl<T> PartialEq for JRef<T> {
    #[inline(always)]
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Eq for JRef<T> {}
// The simulation shares handles between worker threads; the parallel executor makes sure
// two threads never touch the same object at the same time.
unsafe impl<T> Send for JRef<T> {}
unsafe impl<T> Sync for JRef<T> {}

impl<T> JRef<T> {
    pub const NULL: JRef<T> = JRef(std::ptr::null_mut());
    #[inline(always)]
    pub const fn null() -> JRef<T> {
        JRef(std::ptr::null_mut())
    }
    #[inline(always)]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
    /// The pointer, after Java's null check.
    #[inline(always)]
    pub fn p(self) -> *mut T {
        if self.0.is_null() {
            npe()
        }
        self.0
    }
    /// The same handle, after Java's null check.
    #[inline(always)]
    pub fn nn(self) -> JRef<T> {
        if self.0.is_null() {
            npe()
        }
        self
    }
}

impl<T: GcObj> JRef<T> {
    /// `new T(...)`: moves the object to the GC heap.
    #[inline]
    pub fn alloc(v: T) -> JRef<T> {
        let p = Box::into_raw(Box::new(v));
        gc::register(p);
        JRef(p)
    }
}

#[cold]
#[inline(never)]
fn npe() -> ! {
    panic!("java.lang.NullPointerException")
}
