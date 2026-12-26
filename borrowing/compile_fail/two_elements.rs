fn main() {
    let mut points = vec![10, 20, 30];
    let left = &mut points[0];
    let right = &mut points[1];
    *left += 1;
    *right += 2;
    println!("{points:?}");
}
