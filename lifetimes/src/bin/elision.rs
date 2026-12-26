// 省略規則で書かずに済む関数と、展開した形
struct Shelf {
    name: String,
    books: Vec<String>,
}

impl Shelf {
    // 規則3: &self のライフタイムが戻り値に割り当てられる
    fn name(&self) -> &str {
        &self.name
    }

    // 規則3: 戻り値は self を借りる。keyword は借りない
    fn find(&self, keyword: &str) -> Option<&String> {
        self.books.iter().find(|title| title.contains(keyword))
    }
}

// 規則2: 参照の引数が1つなら、戻り値も同じライフタイム
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

// 上の first_word を省略せずに書いた形。clippy の「省略できる」という指摘は止める
#[allow(clippy::needless_lifetimes)]
fn first_word_explicit<'a>(text: &'a str) -> &'a str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let text = String::from("hello rust world");
    println!("{} {}", first_word(&text), first_word_explicit(&text));

    let shelf = Shelf {
        name: String::from("技術書"),
        books: vec![String::from("Rust 入門"), String::from("Go 入門")],
    };
    let found;
    {
        let keyword = String::from("Rust");
        found = shelf.find(&keyword);
    } // keyword が消えても、found は shelf を借りているので使える
    println!("{}: {found:?}", shelf.name());
}
