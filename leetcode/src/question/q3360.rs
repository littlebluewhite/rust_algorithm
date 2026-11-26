pub fn can_alice_win(mut n: i32) -> bool {
    let mut flag = false;
    for i in (1..=10).rev(){
        if n<i{
            return flag;
        }else{
            n-= i;
            flag = !flag;
        }
    }
    flag
}