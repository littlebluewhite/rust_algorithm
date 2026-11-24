pub fn find_subtree_sizes(parent: Vec<i32>, s: String) -> Vec<i32> {
    enum Event{
        Enter(usize),
        Exit{
            previous_same: Option<usize>,
            node: usize
        }
    }
    let labels = s.as_bytes();
    let n = parent.len();
    let mut children = vec![Vec::new(); n];
    for(i, &p) in parent.iter().enumerate().skip(1) {
        children[p as usize].push(i);
    }
    let mut nearest: Vec<Option<usize>> = vec![None; 26];
    let mut ans: Vec<i32> = vec![1; n];
    let mut stack = vec![Event::Enter(0)];
    while stack.len() > 0 {
        match stack.pop().unwrap() {
            Event::Enter(node) => {
                let letter = (labels[node] - b'a') as usize;
                let previous_same = nearest[letter];
                nearest[letter] = Some(node);
                stack.push(Event::Exit{previous_same, node});
                for &child in children[node].iter().rev() {
                    stack.push(Event::Enter(child));
                }
            },
            Event::Exit{previous_same, node} => {
                let letter = (labels[node] - b'a') as usize;
                nearest[letter] = previous_same;
                if node != 0{
                    let new_parent = if let Some(p) = previous_same { p } else { parent[node] as usize };
                    ans[new_parent] += ans[node];
                }
            }
        }
    }
    ans
}