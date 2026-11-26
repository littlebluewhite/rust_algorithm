pub fn max_length(nums: Vec<i32>) -> i32 {
    const PRIMES: [i32;4] = [2, 3, 5, 7];
    let mut best = 2;
    let mut left = 0;
    let mut last_plut_one = vec![0;4];
    for (right, num) in nums.iter().enumerate() {
        for (slot, prime) in PRIMES.iter().enumerate() {
            if num % prime == 0 {
                left = left.max(last_plut_one[slot]);
                last_plut_one[slot] = right+1;
            }
        }
        best = best.max(right - left + 1);
    }
    best as i32
}