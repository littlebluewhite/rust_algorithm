pub fn second_highest(s: String) -> i32 {
    let mut first:i32 = -1;
    let mut second:i32 = -1;
    let b = s.as_bytes();
    for &c in b {
        if c.is_ascii_digit() == false {
            continue;
        }
        let d = (c - b'0') as i32;
        if d > first {
            second = first;
            first = d;
        } else if d < first && d > second {
            second = d;
        }
    }
    second
}