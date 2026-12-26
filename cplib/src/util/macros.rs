/// `nest!(void; 2; 3) = vec[0..2][0..3]: [[vec![]; 3]; 2]`
/// 
/// `nest!(e; 2; 3) = vec[0..2][0..3]: [[e; 3]; 2]`
#[macro_export]
macro_rules! nest {
    (@parse [$($l:tt)*] for $p:pat in $($iter:tt)+) => {
        ($($iter)+).into_iter().map(|$p| $($l)*).collect::<Vec<_>>()
    };
    (@parse [$($l:tt)*] $m:tt $($r:tt)*) => {
        nest!(@parse [$($l)* $m] $($r)*)
    };
    
    // void が打ちやすくて void になってしまっているが、変すぎる。
    [void; $n:expr] => { std::vec![std::vec![]; $n] };
    [void; $n:expr $(;$m:expr)+] => { std::vec![crate::nest![void$(;$m)+]; $n] };
    
    // [$l:tt @for $r:tt] => {};
    // [$ev:expr @for $i:tt in $rg:expr] => { $rg.into_iter().map(|$i| $ev).collect::<Vec<_>>() };
    
    [$($v:expr),* $(,)?] => { std::vec![$($v),*] };
    [$e:expr; $n:expr] => { std::vec![$e; $n] };
    [$e:expr; $n:expr $(;$m:expr)+] => { std::vec![crate::nest![$e $(;$m)+]; $n] };
    
    [$($t:tt)*] => { nest!(@parse [] $($t)*) };
}

#[macro_export]
macro_rules! min {
    ($x:expr, $y:expr) => {{ let (x, y) = ($x, $y); if x <= y { x } else { y } }};
    ($($vl:expr),+) => { [$($vl),+].into_iter().reduce(|x,y| if x <= y {x} else {y}).unwrap() }
}

#[macro_export]
macro_rules! max {
    ($x:expr, $y:expr) => {{ let (x, y) = ($x, $y); if x >= y { x } else { y } }};
    ($($vl:expr),+) => { [$($vl),+].into_iter().reduce(|x,y| if x >= y {x} else {y}).unwrap() }
}

/// `min(values) < dst` であるとき `true` を返す。
#[macro_export]
macro_rules! chmin {
    ($dst:expr, $v:expr) => {{ let v = $v; if v < $dst { $dst = v; true } else { false } }};
    ($dst:expr, $($vl:expr),+) => { crate::chmin!($dst, crate::min!($($vl),+)) }
}

/// `dst < max(values)` であるとき `true` を返す。
#[macro_export]
macro_rules! chmax {
    ($dst:expr, $v:expr) => {{ let v = $v; if $dst < v { $dst = v; true } else { false } }};
    ($dst:expr, $($vl:expr),+) => { crate::chmax!($dst, crate::max!($($vl),+)) }
}

#[macro_export]
macro_rules! range {
    (@acc($x:expr) & $y:expr) => {{ let (mut x, y) = ($x, $y); chmax!(x.0, y.0); chmin!(x.1, y.1); x }};
    (@acc($x:expr) | $y:expr) => {{ let (mut x, y) = ($x, $y); chmin!(x.0, y.0); chmax!(x.1, y.1); x }};
    (@acc($($t:tt)*) $u:tt $($v:tt)*) => { range!(@acc($($t)* $u) $($v)*) };
    ($($t:tt)*) => { range!(@acc() $($t)*) };
}

#[macro_export]
macro_rules! vadd {
    ($v:expr, -$x:literal) => {{ let x = $x; for e in &mut $v { *e -= x; } }};
    ($v:expr, $x:expr) => {{ let x = $x; for e in &mut $v { *e += x; } }}
}

/// for modint
#[macro_export]
macro_rules! o {
    (@acc($($x:tt)*) += $($y:tt)*) => { let t = $($x)* + $($y)*; $($x)* = t; };
    (@acc($($x:tt)*) -= $($y:tt)*) => { let t = $($x)* - $($y)*; $($x)* = t; };
    (@acc($($x:tt)*) *= $($y:tt)*) => { let t = $($x)* * $($y)*; $($x)* = t; };
    (@acc($($x:tt)*) /= $($y:tt)*) => { let t = $($x)* / $($y)*; $($x)* = t; };
    (@acc($($x:tt)*) $t:tt $($y:tt)*) => { o!(@acc($($x)* $t) $($y)*) };
    
    ($($x:tt)*) => { o!(@acc() $($x)*) };
}



/// `mp!(map[key] = value) -> &mut V`
#[macro_export]
macro_rules! mp {
    (@acc($($x:tt)*) [$k:expr] = $y:expr) => { $($x)*.entry($k).or_insert_with(|| $y) };
    (@acc($($x:tt)*) $t:tt $($y:tt)*) => { mp!(@acc($($x)* $t) $($y)*) };
    ($($x:tt)*) => { mp!(@acc() $($x)*) }
}



#[cfg(test)]
mod tests {
    #[test]
    fn test_vadd_neg_expr() {
        let mut v = vec![10i64, 20];
        crate::vadd!(v, -3 + 1);
        assert_eq!(v, vec![8, 18]);

        let mut u = vec![10usize, 20];
        crate::vadd!(u, -1);
        assert_eq!(u, vec![9, 19]);
    }

    #[test]
    fn test_nest_trailing_comma() {
        assert_eq!(crate::nest![1, 2, 3,], vec![1, 2, 3]);
    }
}
