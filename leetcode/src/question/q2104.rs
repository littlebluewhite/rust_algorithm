pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
    sum_extrema(&nums, true) - sum_extrema(&nums, false)
}

fn sum_extrema(nums: &[i32], maximum: bool) -> i64 {
    let n = nums.len();
    let mut stack: Vec<usize> = Vec::with_capacity(n);
    let mut res = 0i64;
    for right in 0..=n {
        while let Some(&mid) = stack.last() {
            let need_pop = right == n
                || (maximum && nums[mid] <= nums[right])
                || (!maximum && nums[mid] >= nums[right]);
            if !need_pop {
                break;
            }
            stack.pop();
            let left_count = stack.last().map_or(mid + 1, |&left| mid - left);
            let right_count = right - mid;
            res += left_count as i64 * right_count as i64 * nums[mid] as i64;
        }
        if right != n{
            stack.push(right);
        }
    }
    res
}
