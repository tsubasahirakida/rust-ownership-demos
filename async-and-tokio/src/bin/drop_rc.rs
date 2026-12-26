use std::rc::Rc;
use std::time::Duration;

use tokio::time::sleep;

// Rc は Send でないが、この形は await の前の drop で通る
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        let name = Rc::new(String::from("集計"));
        drop(name);
        sleep(Duration::from_millis(10)).await;
    });
    handle.await.expect("タスクが失敗しました");
}
