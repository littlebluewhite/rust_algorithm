pub fn minimum_buckets(hamsters: String) -> i32 {
    let b = hamsters.as_bytes();
    let mut ans = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'H' {
            if (i == 0 || b[i - 1] == b'H') && (i + 1 >= b.len() || b[i + 1] == b'H') {
                return -1;
            }
            if i + 1 < b.len() && b[i + 1] == b'.' {
                i += 2;
                ans += 1;
            } else {
                ans += 1;
            }
        }
        i+=1;
    }
    ans
}
