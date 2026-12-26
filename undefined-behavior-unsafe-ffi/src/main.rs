fn main() {
    let mut score = 10;

    // 生ポインタを作るだけなら unsafe は要らない
    let pointer: *mut i32 = &raw mut score;

    // 生ポインタの先を読み書きするのは unsafe な操作
    // SAFETY: pointer は生きている score を指し、ほかに参照はない
    unsafe {
        *pointer += 1;
    }

    println!("score = {score}");
}
