pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut ans = 0;
    let mut left_len = 0;
    let mut right_end = 1;
    for i in 0..n {
        if i + 2 < n && right_end <= i + 1 {
            right_end = i + 2;
            let diff = nums[right_end - 1] - nums[right_end];
            while right_end + 1 < n && nums[right_end] - nums[right_end + 1] == diff {
                right_end += 1;
            }
        }
        ans = ans.max(1 + left_len.max(right_end - i));
        if i > 0 && i < n - 1 {
            let gap = nums[i - 1] - nums[i + 1];
            if gap % 2 == 0 {
                let diff = gap / 2;
                let mut keep_left = 1;
                let mut keep_right = 1;
                if left_len >= 2 && nums[i - 2] - nums[i - 1] == diff {
                    keep_left = left_len;
                }
                if right_end - i >= 2 && nums[i + 1] - nums[i + 2] == diff {
                    keep_right = right_end - i;
                }
                ans = ans.max(keep_left + keep_right + 1);
            }
        }
        if i == 0 {
            left_len = 1;
        } else if i >= 2 && nums[i - 2] - nums[i - 1] == nums[i - 1] - nums[i] {
            left_len += 1;
        } else {
            left_len = 2;
        }
    }
    ans as i32
}
