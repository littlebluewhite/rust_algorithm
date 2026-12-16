pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
    let col = grid[0].len();
    let mut ans = 0;
    ans += count_order(&grid,col);
    ans += count_order(&grid.iter().rev().cloned().collect(),col);
    ans
}

fn count_order(grid: &Vec<Vec<i32>>, n: usize) -> i32 {
    let mut prev = vec![0;n+2];
    let mut curr = vec![0;n+2];
    let mut count = 0;
    for row in grid{
        for col in 0..n{
            let height = if row[col] == 0{
                0
            }else{
                1 + prev[col].min(prev[col+1].min(prev[col+2]))
            };
            curr[col+1] = height;
            count += (height-1).max(0);
        }
        std::mem::swap(&mut prev,&mut curr);
    }
    count
}