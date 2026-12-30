use std::collections::HashMap;
pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
    let mut map = HashMap::new();
    for s in arr.iter() {
        *map.entry(s).or_insert(0) += 1;
    }
    let mut count = 0;
    for s in arr.iter() {
        if map[s] == 1 {
            count += 1;
            if count == k {
                return s.clone();
            }
        }
    }
    "".to_string()
}
