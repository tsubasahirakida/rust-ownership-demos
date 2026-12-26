// 参照を持つ struct
struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    // 戻り値は Parser ではなく、元の文字列（'a）を借りる
    fn first_word(&self) -> &'a str {
        self.input.split_whitespace().next().unwrap_or("")
    }

    fn rest(&self) -> &'a str {
        self.input
            .split_once(' ')
            .map(|(_, rest)| rest)
            .unwrap_or("")
    }
}

fn main() {
    let line = String::from("GET /users HTTP/1.1");

    let method;
    {
        let parser = Parser { input: &line };
        method = parser.first_word();
        println!("残り: {}", parser.rest());
    } // parser はここで消えるが、method は line を借りている
    println!("メソッド: {method}");
}
