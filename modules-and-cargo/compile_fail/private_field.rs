mod shop {
    #[derive(Default)]
    pub struct Cart {
        prices: Vec<u32>,
    }

    impl Cart {
        pub fn len(&self) -> usize {
            self.prices.len()
        }
    }
}

fn main() {
    let cart = shop::Cart::default();
    println!("{} {}", cart.len(), cart.prices.len());
}
