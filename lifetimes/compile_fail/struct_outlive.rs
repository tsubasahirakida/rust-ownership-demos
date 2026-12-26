struct Parser<'a> {
    input: &'a str,
}

fn main() {
    let parser;
    {
        let line = String::from("GET /users");
        parser = Parser { input: &line };
    }
    println!("{}", parser.input);
}
