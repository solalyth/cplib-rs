pub fn floor<T: IntUtil>(l: T, r: T) -> T { l.floor(r).0 }
pub fn floor_rem<T: IntUtil>(l: T, r: T) -> T { l.floor(r).1 }
pub fn ceil<T: IntUtil>(l: T, r: T) -> T { l.ceil(r).0 }
pub fn ceil_rem<T: IntUtil>(l: T, r: T) -> T { l.ceil(r).1 }


pub trait IntUtil: Copy {
    fn floor(self, rhs: Self) -> (Self, Self);
    fn ceil(self, rhs: Self) -> (Self, Self);
}

pub trait UIntUtil: IntUtil {
    fn width(self) -> usize;
    fn test(self, n: usize) -> bool;
    fn rev(self, n: usize) -> Self;
    fn mask(self, n: usize) -> Self;
    
    fn dbg(self, n: usize) -> String;
}

macro_rules! int {
    ($($t:ty),+) => {$(
        impl IntUtil for $t {
            fn floor(self, rhs: Self) -> ($t, $t) {
                assert!(0 < rhs);
                let (q, r) = (self/rhs, self%rhs);
                if r < 0 { (q-1, r+rhs) } else { (q, r) }
            }
            
            fn ceil(self, rhs: Self) -> ($t, $t) {
                assert!(0 < rhs);
                let (q, r) = (self/rhs, self%rhs);
                if 0 < r { (q+1, rhs-r) } else { (q, -r) }
            }
        }
    )+};
}

int!(i32, i64, i128, isize);

macro_rules! uint {
    ($($t:ty),+) => {$(
        impl IntUtil for $t {
            fn floor(self, rhs: Self) -> ($t, $t) {
                (self/rhs, self%rhs)
            }

            fn ceil(self, rhs: Self) -> ($t, $t) {
                let q = (self+rhs-1)/rhs;
                (q, q*rhs-self)
            }
        }

        impl UIntUtil for $t {
            fn width(self) -> usize { if self == 0 {0} else {self.ilog2() as usize+1} }
            fn test(self, n: usize) -> bool { n < <$t>::BITS as usize && self>>n&1 == 1 }
            fn rev(self, n: usize) -> Self { self.reverse_bits() >> <$t>::BITS as usize-n }
            fn mask(self, n: usize) -> Self { self & ((1<<n)-1) }
            
            fn dbg(self, n: usize) -> String { (0..n).rev().map(|i| ['0', '1'][self as usize>>i & 1]).collect() }
        }
    )+};
}

uint!(u32, u64, u128, usize);
