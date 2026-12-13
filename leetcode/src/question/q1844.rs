pub fn replace_digits(s: String) -> String {
    let mut res = String::new();
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if i % 2 == 0 {
            res.push(bytes[i] as char);
        } else {
            let c = bytes[i - 1] as char;
            let d = (bytes[i] - b'0');
            res.push((c as u8 + d) as char);
        }
    }
    res
}