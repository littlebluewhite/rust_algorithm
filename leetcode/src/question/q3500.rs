pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
    let k = k as i64;
    let n = nums.len();
    let mut prefix_nums = vec![0i64; n + 1];
    let mut prefix_cost = vec![0i64; n + 1];
    for i in 0..n {
        prefix_nums[i + 1] = prefix_nums[i] + nums[i] as i64;
        prefix_cost[i + 1] = prefix_cost[i] + cost[i] as i64;
    }
    let mut dp = vec![0i64; n + 1];
    for left in (0..n).rev() {
        let base_cost = k * (prefix_cost[n] - prefix_cost[left]);
        let mut min_cost = i64::MAX;
        for e in left + 1..=n {
            min_cost = min_cost.min(dp[e] + prefix_nums[e] * (prefix_cost[e] - prefix_cost[left]));
        }
        dp[left] = base_cost + min_cost;
    }
    dp[0]
}
