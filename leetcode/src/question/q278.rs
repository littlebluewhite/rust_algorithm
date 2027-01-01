pub fn first_bad_version(n: i32) -> i32 {
    let mut lo = 1;
    let mut hi = n;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if is_bad_version(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

fn is_bad_version(version: i32) -> bool {
    if version >= 4 {
        true
    } else {
        false
    }
}
