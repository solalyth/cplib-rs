pub trait VecUtil {
    type T;
    fn ex(&mut self, len: usize) where Self::T: Clone + Default;
    // fn ex_with(&mut self, len: usize, e: Self::T) where Self::T: Clone;
    fn gex(&mut self, idx: usize) -> &mut Self::T where Self::T: Clone + Default;
}

impl<T> VecUtil for Vec<T> {
    type T = T;
    fn ex(&mut self, len: usize) where Self::T: Clone + Default {
        self.resize(self.len().max(len), Default::default());
    }
    // fn ex_with(&mut self, len: usize, e: Self::T) where Self::T: Clone {
    //     self.resize(self.len().max(len), e);
    // }
    fn gex(&mut self, idx: usize) -> &mut Self::T where Self::T: Clone + Default {
        self.ex(idx+1); &mut self[idx]
    }
}
