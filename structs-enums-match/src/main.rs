// 注文の状態。3つのうちのどれか1つで、持つデータは種類ごとに違う
#[derive(Debug)]
enum OrderStatus {
    Received,
    Shipped { tracking_no: String },
    Cancelled(String),
}

// enum にも impl でメソッドを書ける
impl OrderStatus {
    fn label(&self) -> String {
        match self {
            OrderStatus::Received => "受付".to_string(),
            OrderStatus::Shipped { tracking_no } => format!("発送済み（追跡番号 {tracking_no}）"),
            OrderStatus::Cancelled(reason) => format!("キャンセル（{reason}）"),
        }
    }
}

// データは struct に書く。OrderStatus はあとで定義する enum
#[derive(Debug)]
struct Order {
    id: u32,
    total: u32,
    status: OrderStatus,
}

// 振る舞いは impl ブロックに書く
impl Order {
    // self を取らない関数（関連関数）。Order::new(...) と呼ぶ
    fn new(id: u32, total: u32) -> Self {
        Self {
            id,
            total,
            status: OrderStatus::Received,
        }
    }

    // &self：読むだけ
    fn summary(&self) -> String {
        format!("注文{} {}円 {}", self.id, self.total, self.status.label())
    }

    // &mut self：書き換える
    fn ship(&mut self, tracking_no: &str) {
        self.status = OrderStatus::Shipped {
            tracking_no: tracking_no.to_string(),
        };
    }

    fn cancel(&mut self, reason: &str) {
        self.status = OrderStatus::Cancelled(reason.to_string());
    }

    // self：値そのものを受け取る。呼んだあと、元の変数は使えない
    fn into_receipt(self) -> String {
        format!("領収書 注文{} {}円", self.id, self.total)
    }
}

fn main() {
    let mut first = Order::new(1, 1200);
    println!("{}", first.summary());
    first.ship("AB123");
    println!("{}", first.summary());

    let mut second = Order::new(2, 500);
    second.cancel("在庫切れ");
    println!("{}", second.summary());

    println!("{second:?}");
    println!("{first:#?}");

    println!("{}", first.into_receipt());
}
