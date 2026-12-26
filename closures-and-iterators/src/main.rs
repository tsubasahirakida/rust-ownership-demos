struct Order {
    item: &'static str,
    price: u32,
    quantity: u32,
    paid: bool,
}

// for で書く版
fn summarize_for(orders: &[Order]) -> (u32, Vec<&str>) {
    let mut total = 0;
    let mut items = Vec::new();
    for order in orders {
        if order.paid {
            total += order.price * order.quantity;
            items.push(order.item);
        }
    }
    (total, items)
}

// イテレータで書く版
fn summarize_iter(orders: &[Order]) -> (u32, Vec<&str>) {
    let total = orders
        .iter()
        .filter(|order| order.paid)
        .map(|order| order.price * order.quantity)
        .sum();
    let items = orders
        .iter()
        .filter(|order| order.paid)
        .map(|order| order.item)
        .collect();
    (total, items)
}

fn sample_orders() -> Vec<Order> {
    vec![
        Order {
            item: "ペン",
            price: 120,
            quantity: 3,
            paid: true,
        },
        Order {
            item: "ノート",
            price: 200,
            quantity: 2,
            paid: false,
        },
        Order {
            item: "消しゴム",
            price: 80,
            quantity: 1,
            paid: true,
        },
    ]
}

fn main() {
    let orders = sample_orders();
    let (total, items) = summarize_for(&orders);
    println!("for:        {total}円 {items:?}");
    let (total, items) = summarize_iter(&orders);
    println!("イテレータ: {total}円 {items:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_and_iterator_give_same_result() {
        let orders = sample_orders();
        assert_eq!(summarize_for(&orders), summarize_iter(&orders));
    }

    #[test]
    fn empty_orders_give_zero() {
        assert_eq!(summarize_iter(&[]), (0, Vec::new()));
    }
}
