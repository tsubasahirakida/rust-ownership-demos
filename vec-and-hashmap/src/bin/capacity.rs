fn main() {
    let mut numbers: Vec<u64> = Vec::new();
    let mut capacity = numbers.capacity();
    let mut address = numbers.as_ptr();
    println!("len=0 capacity={capacity}");

    for i in 1..=100 {
        numbers.push(i);
        // 容量が変わった（確保した・確保し直した）ときだけ表示する
        if numbers.capacity() != capacity {
            let moved = numbers.as_ptr() != address;
            capacity = numbers.capacity();
            address = numbers.as_ptr();
            println!(
                "len={:3} capacity={capacity:3} ptr={address:p} moved={moved}",
                numbers.len()
            );
        }
    }

    // 必要な数が分かっているなら、先に確保する
    let mut reserved: Vec<u64> = Vec::with_capacity(100);
    let before = reserved.as_ptr();
    for i in 1..=100 {
        reserved.push(i);
    }
    println!(
        "with_capacity: capacity={} moved={}",
        reserved.capacity(),
        reserved.as_ptr() != before
    );
}
