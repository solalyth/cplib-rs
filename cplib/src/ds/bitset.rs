#[derive(Clone, Default)]
pub struct BitSet(Vec<u64>);

impl BitSet {
    pub fn new() -> Self { BitSet(vec![]) }
    pub fn len(&self) -> usize { self.0.len()*64 }
    pub fn resize(&mut self, n: usize) { self.0.resize((n+63)/64, 0); }
    
    pub fn set(&mut self, n: usize) {
        if self.len() <= n { self.resize(n+1); }
        self.0[n/64] |= 1<<(n%64);
    }
    
    pub fn get(&self, n: usize) -> bool {
        if n < self.len() { self.0[n/64]>>(n%64)&1 == 1 } else { false }
    }
    
    pub fn or(&mut self, r: &Self) {
        if self.len() < r.len() { self.resize(r.len()); }
        for i in 0..r.0.len() { self.0[i] |= r.0[i]; }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitset_set_and_or() {
        let mut bs = BitSet::new();
        bs.set(100);
        bs.set(1);
        assert!(bs.get(100));
        assert!(bs.get(1));

        let mut a = BitSet::new();
        a.set(100);
        let mut b = BitSet::new();
        b.set(1);
        a.or(&b);
        assert!(a.get(100));
        assert!(a.get(1));
    }
}
