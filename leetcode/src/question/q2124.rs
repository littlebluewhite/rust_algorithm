pub fn check_string(s: String) -> bool {
    let bytes = s.as_bytes();
    for i in 1..bytes.len() {
        if bytes[i] < bytes[i-1] {
            return false;
        }
    }
    true
}