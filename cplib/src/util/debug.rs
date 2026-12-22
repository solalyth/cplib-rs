pub static mut EPR_COUNT: u32 = 0;
pub static mut EPR_LIMIT: u32 = 300;

pub fn replace_inf_and_truncate(mut s: String) -> String {
    let (mut res, mut stk) = (String::new(), String::new());
    s.push('*');
    for c in s.chars() {
        if c.is_numeric() || c == '.' { stk.push(c); continue; }
        'a: {
            if let Ok(n) = stk.parse::<u128>() {
                if (998244000..998244353).contains(&n) { res += &format!("{}", n as i32-998244353); break 'a; }
                if 1<<29 <= n && (n.count_ones() == 1 || n.count_ones() == n.trailing_ones()) { res += "inf"; break 'a; }
                // if 1<<59 <= n { res += "inf"; break 'a; }
            }
            res += &stk;
        }
        stk.clear();
        res.push(c);
    }
    res.pop();
    if res.len() > 500 { res.truncate(500); res += "<skipped>"; }
    res
}

pub fn debug_table<T: std::fmt::Debug>(src: &Vec<Vec<T>>, mut imax: usize, mut jmax: usize) {
    if !crate::cplib::LOCAL { return; }
    
    use std::fmt::Write;
    let (mut lmax, mut res) = (2, String::from("     "));
    imax = imax.min(src.len());
    if 0 < imax { jmax = jmax.min(src[0].len()).min(100); }
    let tmp: Vec<Vec<String>> = (0..imax).map(|i| (0..jmax).map(|j| {
        let s = if let Some(x) = src[i].get(j) {
            replace_inf_and_truncate(format!("{x:?}"))
        } else {
            "--".into()
        };
        lmax = lmax.max(s.len());
        s
    }).collect()).collect();
    // if lmax != 0 { jmax = jmax.min(60/lmax); }
    for i in 0..jmax { write!(&mut res, "{i: >lmax$}  ").unwrap(); }
    res += "\n";
    for i in 0..imax {
        write!(&mut res, "{i: >2}: [").unwrap();
        for s in &tmp[i][..jmax] { write!(&mut res, "{s: >lmax$}, ").unwrap(); }
        res.pop(); res.pop(); res += "]\n";
    }
    
    eprintln!("\x1b[38;5;208m--- start epr_table ---\n{res}--- end epr_table ---\n\x1b[0m");
}



#[macro_export]
macro_rules! epr {
    ($($args:tt)*) => {{
        use crate::util::debug::EPR_COUNT;
        if $crate::LOCAL && unsafe {EPR_COUNT} < 300 {
            eprintln!("\x1b[31m{}\x1b[0m", crate::util::debug::replace_inf_and_truncate(format!($($args)*)));
            // eprintln!("\x1b[31m{}\x1b[0m", format!($($args)*));
            unsafe {
                EPR_COUNT += 1;
                if EPR_COUNT == 300 {
                    eprintln!("\x1b[31mepr skipped\x1b[0m");
                }
            }
        }
    }}
}


#[macro_export]
macro_rules! oj_local {
    ($oj:expr, $local:expr) => {
        if $crate::LOCAL { $local } else { $oj }
    };
}


#[macro_export]
macro_rules! table {
    ($t:expr, $x:expr, $y:expr) => {
        crate::util::debug::debug_table($t, $x, $y);
    };
    ($t:expr) => {
        table!($t, !0, !0);
    };
}

#[macro_export]
macro_rules! print_bits {
    ($x:expr, $n:expr) => {
        let (mut s, n, x) = (String::new(), ($n+3).max(1)/4*4, $x);
        for i in 0..n {
            if i%4 == 0 { s.push('_'); }
            s.push(if x>>i & 1 == 0 {'0'} else {'1'});
        }
        s.remove(0);
        epr!("{} ({})", s.chars().rev().collect::<String>(), x);
    };
}
