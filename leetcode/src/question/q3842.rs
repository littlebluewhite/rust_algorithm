pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
    let mut res = vec![false; 101];
    for i in 0..bulbs.len(){
        let num = bulbs[i] as usize;
        res[num] = !res[num];
    }
    res.into_iter().enumerate().filter(|(_, v)| *v).map(|(i, _)| i as i32).collect()
}