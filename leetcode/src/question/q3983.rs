pub fn can_make_subsequence(s: String, t: String) -> bool {
    let s_bytes = s.as_bytes();
    let mut with_one = 0usize;
    let mut exact = 0usize;
    for &c in t.as_bytes(){
        if s_bytes[with_one] == c {
            with_one += 1;
        }
        with_one = with_one.max(exact+1);
        if with_one == s_bytes.len() {
            return true;
        }
        if s_bytes[exact] == c {
            exact += 1;
        }
    }
    false
}