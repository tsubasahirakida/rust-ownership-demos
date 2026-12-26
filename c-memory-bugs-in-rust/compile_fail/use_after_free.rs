fn main() {
    let name = String::from("hello");
    let view = &name; // name を指す参照
    drop(name); // 解放する
    println!("view = {view}");
}
