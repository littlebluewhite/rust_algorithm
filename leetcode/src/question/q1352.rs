struct ProductOfNumbers {
    prefix: Vec<i32>,
}

impl ProductOfNumbers {
    fn new() -> Self {
        ProductOfNumbers { prefix: vec![1] }
    }

    fn add(&mut self, num: i32) {
        if num == 0 {
            self.prefix.truncate(1);
        }else{
            let last = *self.prefix.last().unwrap();
            self.prefix.push(last * num);
        }
    }

    fn get_product(&self, k: i32) -> i32 {
        let len = self.prefix.len()-1;
        if k as usize > len {
            return 0;
        }
        self.prefix[len] / self.prefix[len - k as usize]
    }
}
