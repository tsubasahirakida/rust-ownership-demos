// トレイト：型が持つべきメソッドの集まり
trait Shape {
    // 本体がないメソッドは、実装する型が必ず書く
    fn name(&self) -> String;
    fn area(&self) -> f64;

    // 既定の実装。書かなければ、これが使われる
    fn describe(&self) -> String {
        format!("{}（面積 {:.2}）", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn name(&self) -> String {
        "円".to_string()
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rect {
    fn name(&self) -> String {
        "長方形".to_string()
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    // 既定の実装を上書きする
    fn describe(&self) -> String {
        format!("{} {}x{}", self.name(), self.width, self.height)
    }
}

// ジェネリクス版：T は呼び出しごとに1つの型に決まる
fn total_area<T: Shape>(shapes: &[T]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

// dyn 版：要素ごとに違う型を混ぜられる
fn total_area_dyn(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

fn main() {
    let circles = [Circle { radius: 1.0 }, Circle { radius: 2.0 }];
    let rects = [Rect {
        width: 2.0,
        height: 3.0,
    }];
    println!("円の合計: {:.2}", total_area(&circles));
    println!("長方形の合計: {:.2}", total_area(&rects));

    let mixed: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rect {
            width: 2.0,
            height: 3.0,
        }),
    ];
    for shape in &mixed {
        println!("{}", shape.describe());
    }
    println!("混ぜた合計: {:.2}", total_area_dyn(&mixed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_and_dyn_give_same_total() {
        let rects = [Rect {
            width: 2.0,
            height: 3.0,
        }];
        let boxed: Vec<Box<dyn Shape>> = vec![Box::new(Rect {
            width: 2.0,
            height: 3.0,
        })];
        assert_eq!(total_area(&rects), total_area_dyn(&boxed));
    }
}
