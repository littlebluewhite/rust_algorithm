pub fn resulting_string(s: String) -> String {
    let b = s.as_bytes();
    let mut stack: Vec<u8> = Vec::with_capacity(b.len());
    for &current in b{
        if let Some(&top) = stack.last(){
            if matches!(top.abs_diff(current), 1 | 25){
                stack.pop();
                continue;
            }
        }
        stack.push(current);
    }
    String::from_utf8(stack).unwrap()
}
