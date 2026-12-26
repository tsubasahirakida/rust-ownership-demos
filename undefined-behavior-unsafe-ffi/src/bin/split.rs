// split_at_mut と同じ形を、自分で書く
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let pointer = values.as_mut_ptr(); // 先頭を指す生ポインタ

    assert!(mid <= len); // この行が、下の unsafe の前提を守る

    // SAFETY: mid <= len なので、2つの範囲はどちらも values の中にあり、重ならない
    unsafe {
        (
            std::slice::from_raw_parts_mut(pointer, mid),
            std::slice::from_raw_parts_mut(pointer.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut points = [10, 20, 30];
    let (left, right) = split_at_mut(&mut points, 1);
    left[0] += 1;
    right[0] += 2;
    println!("{points:?}");

    // 引数に bad を渡すと、範囲外の mid で呼ぶ
    if std::env::args().nth(1).as_deref() == Some("bad") {
        split_at_mut(&mut points, 4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_without_overlap() {
        let mut values = [1, 2, 3];
        let (left, right) = split_at_mut(&mut values, 3);
        assert_eq!((left.len(), right.len()), (3, 0));
    }

    #[test]
    #[should_panic]
    fn out_of_range_panics() {
        split_at_mut(&mut [1, 2, 3], 4);
    }
}
