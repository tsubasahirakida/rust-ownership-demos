// File も、持ち主がスコープを抜けると閉じる
use std::fs::{self, File};
use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::temp_dir().join("ownership-and-move-demo.txt");

    {
        let mut file = File::create(&path)?;
        file.write_all("1行目\n".as_bytes())?;
    } // ここで file が破棄され、ファイルが閉じる

    print!("{}", fs::read_to_string(&path)?);
    fs::remove_file(&path)?;
    Ok(())
}
