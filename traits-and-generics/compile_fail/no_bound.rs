trait Shape {
    fn area(&self) -> f64;
}

fn print_area<T>(shape: &T) {
    println!("{}", shape.area());
}

fn main() {}
