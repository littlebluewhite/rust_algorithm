pub fn flip_lights(n: i32, presses: i32) -> i32 {
    let active = (1 << n.min(3)) - 1;
    let flips = [0b111, 0b010, 0b101, 0b001];
    let mut seen = [false; 8];
    for mask in 0u8..16 {
        let used = mask.count_ones() as i32;
        if used > presses || (presses - used) % 2 != 0 {
            continue;
        }
        let mut state = active;
        for (i, &flip) in flips.iter().enumerate() {
            if mask & (1 << i) != 0 {
                state ^= flip;
            }
        }
        seen[(state & active) as usize] = true;
    }
    seen.into_iter().filter(|&x| x).count() as i32
}
