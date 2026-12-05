use std::collections::VecDeque;

pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
    let mut group_count = m as usize;
    let n = n as usize;
    let group_of: Vec<usize> = group
        .into_iter()
        .map(|id| {
            if id == -1 {
                let new_group_id = group_count;
                group_count += 1;
                new_group_id
            } else {
                id as usize
            }
        })
        .collect();
    let mut item_adj = vec![Vec::new(); n];
    let mut item_indegree = vec![0; n];
    let mut group_adj = vec![Vec::new(); group_count];
    let mut group_indegree = vec![0; group_count];
    for (item, left_items) in before_items.into_iter().enumerate() {
        let to_group=group_of[item];
        for left_item in left_items {
            let left_item = left_item as usize;
            let from_group=group_of[left_item];
            if from_group==to_group{
                item_adj[left_item].push(item);
                item_indegree[item]+=1;
            }else{
                group_adj[from_group].push(to_group);
                group_indegree[to_group]+=1;
            }
        }
    }
    let Some(group_order) = topological_sort(&group_adj, group_indegree) else {
        return vec![];
    };
    let Some(item_order) = topological_sort(&item_adj, item_indegree) else {
        return vec![];
    };
    let mut items_by_group = vec![Vec::new(); group_count];
    for item in item_order {
        items_by_group[group_of[item]].push(item as i32);
    }
    let mut answer = Vec::with_capacity(n);
    for group in group_order {
        answer.extend_from_slice(&items_by_group[group]);
    }
    answer
}

fn topological_sort(adj: &[Vec<usize>],mut indegree: Vec<usize>) -> Option<Vec<usize>> {
    let mut order = Vec::with_capacity(adj.len());
    let mut queue = VecDeque::new();
    for (i, &deg) in indegree.iter().enumerate() {
        if deg == 0 {
            queue.push_back(i);
        }
    }
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    if order.len() == adj.len() {
        Some(order)
    } else {
        None
    }
}