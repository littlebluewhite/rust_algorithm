use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn min_deletion(s: String, k: i32) -> i32 {
    let mut map: HashMap<u8, i32> = HashMap::new();
    let b = s.as_bytes();
    let n = b.len();
    for i in 0..n {
        *map.entry(b[i]).or_insert(0) += 1;
    }
    let letter = map.len() as i32;
    let mut need_delete = letter - k;
    if need_delete <= 0 {
        return 0;
    }
    let mut count: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    for (char, freq) in map {
        count.push(Reverse(freq));
    }
    let mut ans = 0;
    while need_delete > 0 {
        if let Some(Reverse(freq)) = count.pop() {
            ans += freq;
            need_delete -= 1;
        }
    }
    ans
}
