pub fn appeal_sum(s: String) -> i64 {
    let mut last = [-1i64;26];
    let mut cur = 0;
    let mut res = 0;
    for (i, &b) in s.as_bytes().iter().enumerate(){
        let idx = (b - b'a') as usize;
        cur += i as i64 - last[idx];
        last[idx] = i as i64;
        res += cur;
    }
    res
}
