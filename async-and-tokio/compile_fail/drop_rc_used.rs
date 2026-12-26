use std::rc::Rc;
use std::time::Duration;

use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        let name = Rc::new(String::from("集計"));
        println!("{name}"); // この1行があると、drop しても通らない
        drop(name);
        sleep(Duration::from_millis(10)).await;
    });
    handle.await.unwrap();
}
