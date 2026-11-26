pub fn max_value(nums: Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut suffix_min = vec![i32::MAX;n+1];
    for i in (0..n).rev(){
        suffix_min[i] = suffix_min[i+1].min(nums[i]);
    }
    let mut pre_max = i32::MIN;
    let mut start = 0usize;
    let mut ans = vec![i32::MAX;n];
    for (right, &num) in nums.iter().enumerate() {
        pre_max = pre_max.max(num);
        if right == n-1 || pre_max <= suffix_min[right+1]{
            for i in start..=right{
                ans[i] = pre_max;
            }
            start = right +1;
        }
    }
    ans
}
