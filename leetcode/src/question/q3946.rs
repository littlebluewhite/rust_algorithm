pub fn maximum_sale_items(items: Vec<Vec<i32>>, budget: i32) -> i32 {
    let budget = budget as usize;
    let max_factor = items.iter().map(|item| item[0]).max().unwrap_or(0) as usize;
    let mut freq = vec![0i32; max_factor + 1];
    for item in items.iter() {
        freq[item[0] as usize] += 1;
    }
    let mut first_buy_stuff = vec![0; max_factor + 1];
    for (i, value) in first_buy_stuff.iter_mut().enumerate().skip(1) {
        if freq[i] != 0 {
            *value = (i..=max_factor).step_by(i).map(|x| freq[x]).sum();
        }
    }
    let (low_price_index, low_price_item) = items
        .iter()
        .enumerate()
        .min_by_key(|(_, item)| item[1])
        .unwrap();
    let (low_price_factor, low_price) = (low_price_item[0] as usize, low_price_item[1] as usize);
    let low_price_first_stuff = first_buy_stuff[low_price_factor];
    let mut dp = vec![0; budget + 1];
    for money in 1..=budget {
        let copied = money / low_price;
        if copied > 0 {
            dp[money] = copied as i32 + low_price_first_stuff - 1;
        }
    }
    for (index, item) in items.iter().enumerate() {
        if index == low_price_index {
            continue;
        }
        let price = item[1] as usize;
        let stuff = first_buy_stuff[item[0] as usize];
        for money in (price..=budget).rev() {
            dp[money] = dp[money].max(dp[money - price] + stuff);
        }
    }
    dp[budget]
}
