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

pub fn debug_table<R>(src: R, imax: usize, jmax: usize)
where
    R: IntoIterator,
    R::Item: IntoIterator,
    <R::Item as IntoIterator>::Item: std::fmt::Debug,
{
    if !crate::cplib::LOCAL { return; }

    use std::fmt::Write;
    let jmax_limit = jmax.min(100);
    let mut lmax = 2;
    let mut tmp: Vec<Vec<String>> = src
        .into_iter()
        .take(imax)
        .map(|row| {
            row.into_iter()
                .take(jmax_limit)
                .map(|x| {
                    let s = replace_inf_and_truncate(format!("{x:?}"));
                    lmax = lmax.max(s.len());
                    s
                })
                .collect()
        })
        .collect();

    let imax = tmp.len();
    let jmax = tmp.iter().map(|r| r.len()).max().unwrap_or(0);
    for row in &mut tmp {
        if row.len() < jmax {
            row.resize(jmax, "--".into());
        }
    }

    let mut res = String::from("     ");
    for i in 0..jmax { write!(&mut res, "{i: >lmax$}  ").unwrap(); }
    res += "\n";
    for i in 0..imax {
        write!(&mut res, "{i: >2}: [").unwrap();
        if jmax > 0 {
            for s in &tmp[i] { write!(&mut res, "{s: >lmax$}, ").unwrap(); }
            res.pop(); res.pop();
        }
        res += "]\n";
    }

    eprintln!("\x1b[38;5;208m--- start epr_table ---\n{res}--- end epr_table ---\n\x1b[0m");
}



#[macro_export]
macro_rules! epr {
    ($($args:tt)*) => {{
        use crate::util::debug::{EPR_COUNT, EPR_LIMIT};
        if $crate::LOCAL && unsafe {EPR_COUNT < EPR_LIMIT} {
            eprintln!("\x1b[31m{}\x1b[0m", crate::util::debug::replace_inf_and_truncate(format!($($args)*)));
            // eprintln!("\x1b[31m{}\x1b[0m", format!($($args)*));
            unsafe {
                EPR_COUNT += 1;
                if EPR_COUNT == EPR_LIMIT {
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
    ($t:expr, $x:expr, $y:expr) => {{
        if $crate::LOCAL {
            $crate::util::debug::debug_table(
                (&$t).into_iter().map(|row| row.into_iter()),
                $x,
                $y,
            );
        }
    }};
    ($t:expr) => {
        $crate::table!($t, !0, !0);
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

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    #[test]
    fn test_table_various_types_without_moving() {
        let vv = vec![vec![1, 2, 3], vec![4, 5, 6]];
        table!(vv);
        table!(&vv);
        table!(vv, 1, 2);
        assert_eq!(vv.len(), 2);

        let vv_non_copy = vec![vec!["a".to_string(), "b".to_string()]];
        table!(vv_non_copy);
        assert_eq!(vv_non_copy[0][0], "a");

        let va = vec![[1, 2], [3, 4]];
        table!(va);
        table!(&va);
        assert_eq!(va.len(), 2);

        let aa = [[10, 20], [30, 40]];
        table!(aa);
        table!(&aa);
        assert_eq!(aa[0][0], 10);

        let slice_of_arrays: &[[i32; 2]] = &aa;
        table!(slice_of_arrays);
        table!(&slice_of_arrays);

        let slice_of_vecs: &[Vec<i32>] = &vv;
        table!(slice_of_vecs);

        let vec_of_slices: Vec<&[i32]> = vec![&aa[0], &aa[1]];
        table!(vec_of_slices);
        assert_eq!(vec_of_slices.len(), 2);

        let slice_of_slices: &[&[i32]] = &vec_of_slices;
        table!(slice_of_slices);

        let vd: VecDeque<VecDeque<i32>> = VecDeque::from([
            VecDeque::from([1, 2]),
            VecDeque::from([3, 4, 5]),
        ]);
        table!(vd);
        assert_eq!(vd.len(), 2);

        let empty: Vec<Vec<i32>> = vec![];
        table!(empty);
        let empty_rows: Vec<Vec<i32>> = vec![vec![], vec![]];
        table!(empty_rows);

        table!(vec![[1, 2], [3, 4]]);
    }
}
