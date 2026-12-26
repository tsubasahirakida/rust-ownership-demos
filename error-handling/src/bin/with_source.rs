// パスのような文脈を持たせ、原因を #[source] で指定する版
use std::error::Error;
use std::fs;
use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("設定ファイル {path} を読めません")]
    Read {
        path: String,
        #[source]
        cause: io::Error,
    },
}

fn read_config(path: &str) -> Result<String, ConfigError> {
    // フィールドが2つあるので From は作れない。map_err で組み立てる
    fs::read_to_string(path).map_err(|cause| ConfigError::Read {
        path: path.to_string(),
        cause,
    })
}

fn main() {
    if let Err(e) = read_config("config/missing.txt") {
        println!("エラー: {e}");
        if let Some(cause) = e.source() {
            println!("  原因: {cause}");
        }
    }
}
