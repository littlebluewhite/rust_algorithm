use std::collections::HashMap;

pub fn max_selected_elements(mut nums: Vec<i32>) -> i32 {
    nums.sort_unstable();
    let mut res = 0;
    let mut map: HashMap<i32, i32> = HashMap::new();
    for num in nums{
        for end in [num+1, num]{
            let value = *map.get(&(end-1)).unwrap_or(&0)+1;
            let now = map.entry(end).or_insert(0);
            *now = (*now).max(value);
            res = res.max(*now);
        }
    }
    res
}