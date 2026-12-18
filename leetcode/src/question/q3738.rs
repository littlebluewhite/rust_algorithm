pub fn longest_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut best = 0;
    let mut prev_start = 0;
    let mut start = 0;
    while start < n {
        let mut end = start + 1;
        while end < n && nums[end] >= nums[end - 1] {
            end += 1;
        }
        let len = end - start;
        best = best.max((len + 1).min(n));
        if start > 0 {
            let prev_len = start - prev_start;
            let change_left = prev_len == 1 || nums[start - 2] <= nums[start];
            let change_right = len == 1 || nums[start - 1] <= nums[start + 1];
            if change_left || change_right {
                best = best.max(prev_len + len);
            }
        }
        prev_start = start;
        start = end;
    }
    best as i32
}
