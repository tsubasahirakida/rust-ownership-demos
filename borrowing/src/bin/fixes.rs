// compile_fail/ の各コードの直し方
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

fn consume(text: String) {
    println!("受け取った: {text}");
}

fn main() {
    // E0499（可変参照が2つ）: 1つ目を使い終えてから2つ目を作る
    let mut name = String::from("Rust");
    let first = &mut name;
    first.push('!');
    let second = &mut name;
    second.push('?');
    println!("{name}");

    // E0499（同じ Vec の2要素）: 範囲を分けて、重ならない2つの可変スライスにする
    let mut points = vec![10, 20, 30];
    let (left, right) = points.split_at_mut(1);
    left[0] += 1;
    right[0] += 2;
    println!("{points:?}");

    // E0502（要素を借りたまま push）: 値をコピーして持つ
    let mut scores = vec![72, 85, 90];
    let top = scores[0];
    scores.push(60);
    println!("{top} {scores:?}");

    // E0502（回しながら push）: 追加する分を別の Vec に作ってから足す
    let mut numbers = vec![1, 2, 3];
    let mut extra = Vec::new();
    for n in &numbers {
        extra.push(n * 10);
    }
    numbers.extend(extra);
    println!("{numbers:?}");

    // E0505（借りたままムーブ）: 参照を使い終えてからムーブする
    let text = String::from("hello");
    let view = &text;
    println!("長さ {}", view.len());
    consume(text);

    // E0596（mut のない変数を可変で借りる）: mut を付ける
    let mut list = Vec::new();
    let edit = &mut list;
    edit.push("a");
    println!("{list:?}");

    // E0507（Vec の要素をムーブ）: 借りるか、clone する
    // Vec の例なので、clippy の「配列でよい」という指摘は止める
    #[allow(clippy::useless_vec)]
    let names = vec![String::from("Aoi"), String::from("Ren")];
    let borrowed = &names[0];
    let owned = names[1].clone();
    println!("{borrowed} {owned}");

    // E0502（メソッドが返した参照を持ったまま &mut self を呼ぶ）: 先に複製する
    let mut todo = Todo {
        titles: vec![String::from("設計")],
    };
    let title = todo.first_title().clone();
    todo.add("実装");
    println!("{title} / {} 件", todo.titles.len());
}
