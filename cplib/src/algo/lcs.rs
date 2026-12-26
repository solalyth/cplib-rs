pub fn lcs<T: PartialEq>(s: &[T], t: &[T]) -> Vec<Vec<usize>> {
    let mut dp = vec![vec![0; t.len()+1]; s.len()+1];
    for i in 0..s.len() {
        for j in 0..t.len() {
            dp[i+1][j+1] = if s[i] == t[j] { dp[i][j]+1 } else { dp[i+1][j].max(dp[i][j+1]) };
        }
    }
    dp
}

pub fn lcs_restore<T: PartialEq + Clone>(s: &[T], t: &[T], dp: &Vec<Vec<usize>>) -> Vec<T> {
    let (mut i, mut j, mut res) = (s.len(), t.len(), vec![]);
    while 0 < i && 0 < j {
        if dp[i][j] == dp[i-1][j] {
            i -= 1;
        } else if dp[i][j] == dp[i][j-1] {
            j -= 1;
        } else {
            res.push(s[i-1].clone());
            i -= 1;
            j -= 1;
        }
    }
    res.reverse();
    res
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lcs_and_restore() {
        let dp = lcs(&[1, 2], &[1, 3]);
        assert_eq!(dp[2][2], 1);
        assert_eq!(lcs_restore(&[1, 2], &[1, 3], &dp), vec![1]);

        let dp_empty = vec![vec![0, 0, 0], vec![0, 0, 0]];
        assert_eq!(lcs_restore(&[1], &[2, 3], &dp_empty), Vec::<i32>::new());

        let dp_valid = vec![
            vec![0, 0, 0],
            vec![0, 1, 1],
            vec![0, 1, 1],
            vec![0, 1, 1],
        ];
        assert_eq!(lcs_restore(&[1, 2, 3], &[1, 4], &dp_valid), vec![1]);
    }
}
