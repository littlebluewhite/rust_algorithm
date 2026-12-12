pub fn max_product(nums: Vec<i32>) -> i64 {
    let mut max1 = i32::MIN;
    let mut max2 = i32::MIN;
    for &num in &nums {
        if num.abs() > max1 {
            max2 = max1;
            max1 = num.abs();
        } else if num.abs() > max2 {
            max2 = num.abs();
        }
    }
    (max1 as i64) * (max2 as i64) * 100000
}