pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
    let mut prefix = String::new();
    for i in 0..words.len() {
        prefix.push_str(&words[i]);
        if prefix == s {
            return true;
        }
    }
    false
}