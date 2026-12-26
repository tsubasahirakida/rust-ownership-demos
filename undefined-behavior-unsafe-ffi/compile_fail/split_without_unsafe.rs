fn split(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    (&mut values[..mid], &mut values[mid..])
}

fn main() {
    let mut points = [10, 20, 30];
    let (left, right) = split(&mut points, 1);
    left[0] += right[0];
}
