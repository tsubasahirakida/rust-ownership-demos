struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    // 'a を書かないと、省略規則で self のライフタイムになる
    fn first_word(&self) -> &str {
        self.input.split_whitespace().next().unwrap_or("")
    }
}

fn main() {
    let line = String::from("GET /users");
    let method;
    {
        let parser = Parser { input: &line };
        method = parser.first_word();
    }
    println!("{method}");
}
