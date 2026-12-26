struct Order {
    shipped: bool,
}

impl Order {
    fn ship(&mut self) {
        self.shipped = true;
    }
}

fn main() {
    let order = Order { shipped: false };
    order.ship();
    println!("{}", order.shipped);
}
