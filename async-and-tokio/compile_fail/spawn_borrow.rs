#[tokio::main]
async fn main() {
    let name = String::from("集計");
    let handle = tokio::spawn(async {
        println!("{name}");
    });
    handle.await.unwrap();
}
