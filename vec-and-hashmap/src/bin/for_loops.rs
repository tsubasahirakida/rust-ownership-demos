fn main() {
    let mut titles = vec![String::from("設計"), String::from("実装")];

    // &titles: 要素を読む。型は &String
    for title in &titles {
        println!("読む: {title}");
    }

    // &mut titles: 要素を書き換える。型は &mut String
    for title in &mut titles {
        title.push_str("（済）");
    }
    println!("{titles:?}");

    // titles: 要素を受け取る。型は String。titles はこの後使えない
    let mut archive = Vec::new();
    for title in titles {
        archive.push(title);
    }
    println!("保管: {archive:?}");
}
