use std::ops::Add;

pub trait IterUtil: Iterator + Sized {
    fn vec(self) -> Vec<Self::Item> { self.collect() }
    fn count_if(self, mut f: impl FnMut(Self::Item) -> bool) -> usize { let mut t = 0; for x in self { if f(x) { t += 1; } } t }
    fn summ(self) -> Self::Item where Self::Item: Add<Output = Self::Item> + Default {
        self.fold(Default::default(), Add::add)
    }
}

impl<I: Iterator> IterUtil for I {}
