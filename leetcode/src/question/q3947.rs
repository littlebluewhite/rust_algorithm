pub fn maximum_sale_items(items: Vec<Vec<i32>>, budget: i32) -> i32 {
    let min_price = items.iter().map(|item| item[1]).min().unwrap_or(0);
    let max_factor = items.iter().map(|item| item[0]).max().unwrap_or(0) as usize;
    let mut freq = vec![0; max_factor + 1];
    for item in &items {
        freq[item[0] as usize] += 1;
    }
    let mut gift_limit = vec![0; max_factor + 1];
    for (factor, limit) in gift_limit.iter_mut().enumerate().skip(1) {
        if freq[factor] != 0 {
            *limit = (factor..=max_factor)
                .step_by(factor)
                .map(|f| freq[f])
                .sum::<i32>()
                - 1;
        }
    }
    let mut gift_option = Vec::new();
    for item in items.iter() {
        let price = item[1];
        let limit = gift_limit[item[0] as usize];
        if limit > 0 && price < min_price * 2 {
            gift_option.push((price, limit));
        }
    }
    gift_option.sort_unstable_by_key(|&(price, _)| price);
    let mut total = 0;
    let mut remaining = budget;
    for (price, limit) in gift_option {
        if price > remaining {
            break;
        }
        let use_count = limit.min(remaining / price);
        total += use_count*2;
        remaining -= use_count * price;
    }
    total + remaining / min_price
}
