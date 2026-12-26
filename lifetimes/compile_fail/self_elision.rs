struct Shelf {
    name: String,
}

impl Shelf {
    fn label(&self, fallback: &str) -> &str {
        if self.name.is_empty() {
            fallback
        } else {
            &self.name
        }
    }
}

fn main() {
    let shelf = Shelf {
        name: String::new(),
    };
    println!("{}", shelf.label("未分類"));
}
