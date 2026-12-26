// コンパイルは通るが、警告が出る例
struct Parser<'a> {
    input: &'a str,
}

fn parse(line: &str) -> Parser {
    Parser { input: line }
}

fn main() {
    println!("{}", parse("GET /users").input);
}
