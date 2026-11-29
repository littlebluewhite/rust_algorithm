struct DSU {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DSU {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }
    fn find(&mut self, node: usize) -> usize {
        if self.parent[node] != node {
            self.parent[node] = self.find(self.parent[node]);
        }
        self.parent[node]
    }
    fn merge_roots(&mut self, mut a: usize, mut b: usize) {
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
    }
}

pub fn friend_requests(n: i32, restrictions: Vec<Vec<i32>>, requests: Vec<Vec<i32>>) -> Vec<bool> {
    let mut res = Vec::with_capacity(requests.len());
    let mut dsu = DSU::new(n as usize);
    for request in requests {
        let a = dsu.find(request[0] as usize);
        let b = dsu.find(request[1] as usize);
        if a == b {
            res.push(true);
            continue;
        }
        let blocked = restrictions.iter().any(|pair| {
            let rx = dsu.find(pair[0] as usize);
            let ry = dsu.find(pair[1] as usize);
            (rx == a && ry == b) || (rx == b && ry == a)
        });
        if !blocked{
            dsu.merge_roots(a, b);
        }
        res.push(!blocked);
    }
    res
}
