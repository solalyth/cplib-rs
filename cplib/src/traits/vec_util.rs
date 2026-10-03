pub trait VecUtil {
    type T;
    /// - `extend_len(len, e)` ... 短いなら伸ばす
    /// - `trauncate(len)` ... 長いなら縮める
    /// - `resize(len, e)` ... 長さをちょうど `len` にする
    fn extend_len(&mut self, len: usize, e: Self::T) where Self::T: Clone;
}

impl<T> VecUtil for Vec<T> {
    type T = T;
    fn extend_len(&mut self, len: usize, e: T) where T: Clone {
        if self.len() < len { self.resize(len, e); }
    }
}
