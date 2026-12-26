async fn save() {
    println!("保存した");
}

async fn run() {
    save(); // .await を忘れている
}

fn main() {
    let _future = run();
}
