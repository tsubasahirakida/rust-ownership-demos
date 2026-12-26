use std::mem::size_of;

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

fn main() {
    println!("&Circle          {}", size_of::<&Circle>());
    println!("&dyn Shape       {}", size_of::<&dyn Shape>());
    println!("Box<Circle>      {}", size_of::<Box<Circle>>());
    println!("Box<dyn Shape>   {}", size_of::<Box<dyn Shape>>());

    let circle = Circle { radius: 1.0 };
    let shape: &dyn Shape = &circle;
    println!("area             {:.2}", shape.area());
}
