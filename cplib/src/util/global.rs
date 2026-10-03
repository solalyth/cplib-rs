use std::{cell::UnsafeCell, fmt::Debug, mem::MaybeUninit, ops::Deref};

/// `Deref, Debug`
pub struct Global<T>(UnsafeCell<MaybeUninit<T>>);

impl<T> Global<T> {
    pub const fn uninit() -> Self { Self(UnsafeCell::new(MaybeUninit::uninit())) }
    pub const fn new(x: T) -> Self { Self(UnsafeCell::new(MaybeUninit::new(x))) }
    pub fn set_global(&self, value: T) { unsafe { (*self.0.get()).write(value); } }
    pub fn get_global(&self) -> &T { unsafe { (&mut *self.0.get()).assume_init_ref() } }
    pub fn get_mut_global(&self) -> &mut T { unsafe { (&mut *self.0.get()).assume_init_mut() } }
}

impl<T> Deref for Global<T> { type Target = T; fn deref(&self) -> &Self::Target { self.get_global() } }
impl<T: Debug> Debug for Global<T> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{:?}", self.get_global()) } }
unsafe impl<T> Sync for Global<T> {}



/// - `gl!(var: T)` 定義
/// - `gl!(var = val)` 初期化
/// - `gl!(var) -> &mut T` 可変参照
#[macro_export] macro_rules! gl {
    ($var:ident: $t:ty = $x:expr) => {
        static $var: crate::util::global::Global<$t> = crate::util::global::Global::<$t>::new($x);
    };
    ($var:ident: $t:ty) => {
        static $var: crate::util::global::Global<$t> = crate::util::global::Global::uninit();
    };
    ($var:ident = $x:expr) => {
        $var.set_global($x);
    };
    ($var:ident) => {
        $var.get_mut_global()
    };
    // (& $var:ident) => {
    //     $var.get_global()
    // }
}
