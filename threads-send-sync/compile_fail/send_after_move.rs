use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    let report = String::from("完了");
    tx.send(report).unwrap();
    println!("送った: {report}");
    println!("{:?}", rx.recv());
}
