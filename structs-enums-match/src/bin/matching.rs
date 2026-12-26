#[allow(dead_code)] // この例では Cancelled の理由を読まない
enum OrderStatus {
    Received,
    Shipped { tracking_no: String },
    Cancelled(String),
}

fn note(status: &OrderStatus) -> String {
    match status {
        // ガード。パターンに当たり、かつ if の条件が真のときだけ選ばれる
        OrderStatus::Shipped { tracking_no } if tracking_no.is_empty() => {
            "追跡番号が未登録".to_string()
        }
        // 値の束縛。中のデータに tracking_no という名前を付けて使う
        OrderStatus::Shipped { tracking_no } => format!("配送中（{tracking_no}）"),
        // | は「または」。_ はその位置の値を使わない
        OrderStatus::Received | OrderStatus::Cancelled(_) => "配送なし".to_string(),
    }
}

fn main() {
    let statuses = [
        OrderStatus::Received,
        OrderStatus::Shipped {
            tracking_no: String::new(),
        },
        OrderStatus::Shipped {
            tracking_no: "AB123".to_string(),
        },
        OrderStatus::Cancelled("在庫切れ".to_string()),
    ];
    for status in &statuses {
        println!("{}", note(status));
    }
}
