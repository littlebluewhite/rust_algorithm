pub fn smallest_unique_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut lcp = vec![0; n + 1];
    let (suffixes, rank) = suffix_offer(&nums);
    let mut common = 0;
    for start in 0..n {
        let pos = rank[start] - 1;
        if pos == 0 {
            common = 0;
            continue;
        }
        let previous = suffixes[pos - 1];
        while start + common < n
            && previous + common < n
            && nums[start + common] == nums[previous + common]
        {
            common += 1;
        }
        lcp[pos] = common;
        common = common.saturating_sub(1);
    }
    let mut best = n;
    for (pos, &start) in suffixes.iter().enumerate() {
        let overlap = lcp[pos].max(lcp[pos + 1]);
        if overlap < n - start {
            best = best.min(overlap + 1);
        }
    }
    best as i32
}

fn suffix_offer(nums: &[i32]) -> (Vec<usize>, Vec<usize>) {
    let n = nums.len();
    let mut suffixes: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = nums.iter().map(|&value| value as usize).collect();
    let mut width = 1;
    loop {
        let key = |start: usize| (rank[start], rank.get(start + width).copied().unwrap_or(0));
        suffixes.sort_unstable_by_key(|&start| key(start));
        let mut next_rank = vec![0; n];
        next_rank[suffixes[0]] = 1;
        for pos in 1..n {
            let same = key(suffixes[pos]) == key(suffixes[pos - 1]);
            next_rank[suffixes[pos]] = next_rank[suffixes[pos - 1]] + usize::from(!same);
        }
        rank = next_rank;
        if rank[suffixes[n - 1]] == n {
            return (suffixes, rank);
        }
        width *= 2;
    }
}
