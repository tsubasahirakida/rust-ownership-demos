struct Parser {
    input: &str,
}

fn main() {
    let parser = Parser { input: "GET /users" };
    println!("{}", parser.input);
}
