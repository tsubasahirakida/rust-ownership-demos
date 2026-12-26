struct Todo {
    titles: Vec<String>,
}

impl Todo {
    fn first_title(&self) -> &String {
        &self.titles[0]
    }

    fn add(&mut self, title: &str) {
        self.titles.push(title.to_string());
    }
}

fn main() {
    let mut todo = Todo {
        titles: vec![String::from("設計")],
    };
    let title = todo.first_title();
    todo.add("実装");
    println!("{title}");
}
