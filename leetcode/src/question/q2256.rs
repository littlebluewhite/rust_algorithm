pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
    let n = nums.len() as i64;
    let sum:i64 = nums.iter().map(|&x| x as i64).sum();
    let mut min_diff = i64::MAX;
    let mut min_index = -1;
    let mut now = 0;
    for i in 0..n{
        let value = nums[i as usize];
        now += value as i64;
        let left = now / (i+ 1);
        let right = if i == n - 1 { 0 } else { (sum - now) / (n - i- 1) };
        let diff = (left - right).abs();
        if diff < min_diff {
            min_diff = diff;
            min_index = i;
        }
    }
    min_index as i32
}