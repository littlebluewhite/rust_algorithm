use std::collections::HashMap;

struct DSU{
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DSU{
    fn new(n: usize) -> Self {
        let parent = (0..n).collect();
        let size = vec![1; n];
        DSU { parent, size }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);
        if root_x != root_y {
            if self.size[root_x] < self.size[root_y] {
                self.parent[root_x] = root_y;
                self.size[root_y] += self.size[root_x];
            } else {
                self.parent[root_y] = root_x;
                self.size[root_x] += self.size[root_y];
            }
        }
    }
}

pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
    let mut dsu = DSU::new(s.len());
    for pair in pairs {
        dsu.union(pair[0] as usize, pair[1] as usize);
    }
    let mut groups: HashMap<usize, Vec<char>> = HashMap::new();
    for (i, c) in s.chars().enumerate() {
        groups.entry(dsu.find(i)).or_insert_with(Vec::new).push(c);
    }
    for group in groups.values_mut() {
        group.sort_unstable_by(|a, b| b.cmp(a));
    }
    let mut result = String::new();
    for i in 0..s.len() {
        let root = dsu.find(i);
        let chars = groups.get_mut(&root).unwrap();
        result.push(chars.pop().unwrap());
    }
    result
}