// compile_fail/hidden_lifetime.rs の警告を直した形
struct Parser<'a> {
    input: &'a str,
}

fn parse(line: &str) -> Parser<'_> {
    Parser { input: line }
}

fn main() {
    println!("{}", parse("GET /users").input);
}
