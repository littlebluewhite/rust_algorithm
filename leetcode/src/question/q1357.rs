use std::collections::HashMap;

struct Cashier {
    now: i32,
    n: i32,
    discount: i32,
    map: HashMap<i32,i32>,
}


impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut map = HashMap::new();
        for i in 0..products.len() {
            map.insert(products[i], prices[i]);
        }
        Self {
            now: 0,
            n,
            discount,
            map,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut total = 0;
        self.now += 1;
        for i in 0..product.len() {
            total += self.map[&product[i]] * amount[i];
        }
        if self.now % self.n == 0{
            total as f64*((100-self.discount) as f64 / 100.0)
        }else{
            total as f64
        }
    }
}
