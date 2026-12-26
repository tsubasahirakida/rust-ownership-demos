#[allow(dead_code)] // この例では Cancelled を使わない
enum OrderStatus {
    Received,
    Shipped { tracking_no: String },
    Cancelled(String),
}

// 3つの関数はどれも「追跡番号があれば表示し、なければ未発送」という同じ処理

// if let：1つのパターンに当たるときだけ処理する
#[allow(clippy::collapsible_if)] // let chains との比較のために入れ子のまま残す
fn with_if_let(status: &OrderStatus) -> String {
    if let OrderStatus::Shipped { tracking_no } = status {
        if !tracking_no.is_empty() {
            return format!("追跡番号 {tracking_no}");
        }
    }
    "未発送".to_string()
}

// let else：当たらないときは、else の中で抜ける
fn with_let_else(status: &OrderStatus) -> String {
    let OrderStatus::Shipped { tracking_no } = status else {
        return "未発送".to_string();
    };
    if tracking_no.is_empty() {
        return "未発送".to_string();
    }
    format!("追跡番号 {tracking_no}")
}

// let chains：パターンと条件を && でつなぐ
fn with_let_chain(status: &OrderStatus) -> String {
    if let OrderStatus::Shipped { tracking_no } = status
        && !tracking_no.is_empty()
    {
        format!("追跡番号 {tracking_no}")
    } else {
        "未発送".to_string()
    }
}

fn main() {
    let statuses = [
        OrderStatus::Received,
        OrderStatus::Shipped {
            tracking_no: "AB123".to_string(),
        },
        OrderStatus::Shipped {
            tracking_no: String::new(),
        },
    ];
    for status in &statuses {
        println!(
            "{} / {} / {}",
            with_if_let(status),
            with_let_else(status),
            with_let_chain(status)
        );
    }
}
