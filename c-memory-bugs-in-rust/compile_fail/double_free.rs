fn main() {
    let name = String::from("hello");
    drop(name); // ここで解放される
    drop(name); // もう一度解放しようとする
}
