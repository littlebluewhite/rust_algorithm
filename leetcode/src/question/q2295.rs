use std::collections::HashMap;

pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
    let mut indexes: HashMap<i32, usize> = HashMap::new();
    let n = nums.len();
    for i in 0..n{
        indexes.insert(nums[i], i);
    }
    for operation in operations {
        let old = operation[0];
        let new = operation[1];
        let index = indexes[&old];
        nums[index] = new;
        indexes.remove(&old);
        indexes.insert(new, index);
    }
    nums
}