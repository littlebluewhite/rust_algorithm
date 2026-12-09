use std::collections::HashMap;

pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    let mut map:HashMap<u8, Vec<u8>> = HashMap::new();
    for m in mappings {
        map.entry(m[0] as u8).or_insert(vec![]).push(m[1] as u8);
    }
    let s_bytes = s.as_bytes();
    let sub_bytes = sub.as_bytes();
    for i in 0..s_bytes.len()-sub_bytes.len()+1 {
        let mut j = 0;
        while j < sub_bytes.len() {
            if s_bytes[i+j] != sub_bytes[j] && map.get(&sub_bytes[j]).is_none_or(|v| !v.contains(&s_bytes[i+j])) {
                break;
            }
            j += 1;
        }
        if j == sub_bytes.len() {
            return true;
        }
    }
    false
}