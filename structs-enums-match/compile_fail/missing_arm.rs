#[allow(dead_code)]
enum OrderStatus {
    Received,
    Shipped { tracking_no: String },
    Cancelled(String),
    Returned, // あとから足した「返品」
}

fn label(status: &OrderStatus) -> &'static str {
    match status {
        OrderStatus::Received => "受付",
        OrderStatus::Shipped { .. } => "発送済み",
        OrderStatus::Cancelled(_) => "キャンセル",
    }
}

fn can_cancel(status: &OrderStatus) -> bool {
    match status {
        OrderStatus::Received => true,
        _ => false,
    }
}

fn main() {
    let status = OrderStatus::Returned;
    println!("{} {}", label(&status), can_cancel(&status));
}
