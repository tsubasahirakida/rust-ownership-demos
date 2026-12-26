// 呼ぶ側が「pointer は有効」を守る、という関数
unsafe fn read(pointer: *const i32) -> i32 {
    *pointer
}

fn main() {
    let score = 10;
    // SAFETY: score を指すポインタは有効
    println!("{}", unsafe { read(&raw const score) });
}
