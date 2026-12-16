pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut res = vec![];
    let m = land.len();
    let n = land[0].len();
    for i in 0..m {
        for j in 0..n {
            if land[i][j] == 0 || (i > 0 && land[i - 1][j] == 1) || (j > 0 && land[i][j - 1] == 1) {
                continue;
            }
            let mut x = i;
            let mut y = j;
            while x + 1 < m && land[x + 1][j] == 1 {
                x += 1;
            }
            while y + 1 < n && land[i][y + 1] == 1 {
                y += 1;
            }
            res.push(vec![i as i32, j as i32, x as i32, y as i32]);
        }
    }
    res
}
