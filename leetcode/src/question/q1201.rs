pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
    let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
    let mut left = a.min(b).min(c);
    let mut right = left*n.min(2_000_000_000);
    while left < right {
        let mid = left + (right - left) / 2;
        let count = mid / a + mid / b + mid / c - mid / lcm(a, b) - mid / lcm(a, c) - mid / lcm(b, c) + mid / lcm(lcm(a, b), c);
        if count < n {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left as i32
}

fn lcm(a: i64, b:i64)-> i64{
    a / gcd(a, b) * b
}

fn gcd(mut a: i64,mut b: i64) -> i64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}