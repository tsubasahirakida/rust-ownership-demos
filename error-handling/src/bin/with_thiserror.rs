// 同じエラー型を thiserror で書く版
use std::error::Error;
use std::fs;
use std::io;
use std::num::ParseIntError;

use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("設定ファイルを読めません")]
    Read(#[from] io::Error),
    #[error("数値として読めません")]
    Parse(#[from] ParseIntError),
    #[error("workers は 1〜64 で指定してください（指定値: {0}）")]
    OutOfRange(u32),
}

fn load_workers(path: &str) -> Result<u32, ConfigError> {
    let text = fs::read_to_string(path)?;
    let workers: u32 = text.trim().parse()?;
    if !(1..=64).contains(&workers) {
        return Err(ConfigError::OutOfRange(workers));
    }
    Ok(workers)
}

fn main() {
    for path in ["config/missing.txt", "config/too_big.txt"] {
        println!("== {path}");
        if let Err(e) = load_workers(path) {
            println!("エラー: {e}");
            if let Some(cause) = e.source() {
                println!("  原因: {cause}");
            }
        }
    }
}
