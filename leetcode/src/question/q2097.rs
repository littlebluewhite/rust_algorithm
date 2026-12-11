use std::collections::HashMap;

pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut outgoing: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut balance: HashMap<i32, i32> = HashMap::new();
    let n = pairs.len();
    let mut start = pairs[0][0];
    for pair in pairs {
        let (from, to) = (pair[0], pair[1]);
        outgoing.entry(from).or_default().push(to);
        *balance.entry(from).or_default() += 1;
        *balance.entry(to).or_default() -= 1;
    }
    if let Some((&vertex, _)) = balance.iter().find(|&(_, &difference)| difference == 1) {
        start = vertex;
    }
    let mut stack = vec![start];
    let mut arrangement = Vec::with_capacity(n);
    while let Some(&u) = stack.last() {
        if let Some(v) = outgoing.get_mut(&u).and_then(|neighbors| neighbors.pop()) {
            stack.push(v);
        } else {
            stack.pop();
            if let Some(&previous) = stack.last() {
                arrangement.push(vec![previous, u]);
            }
        }
    }
    arrangement.reverse();
    arrangement
}
