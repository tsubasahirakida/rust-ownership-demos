// free にあたる呼び出しを書かなくても、スコープの終わりで解放される
struct Buffer {
    id: u32,
    data: Vec<u8>,
}

impl Drop for Buffer {
    fn drop(&mut self) {
        println!("解放: buffer {}", self.id);
    }
}

fn main() {
    for id in 1..=3 {
        let buf = Buffer {
            id,
            data: vec![b'a'; 1024],
        };
        println!("使用: buffer {} ({} バイト)", buf.id, buf.data.len());
    } // 1周ごとに、ここで buf が破棄される
    println!("done");
}
