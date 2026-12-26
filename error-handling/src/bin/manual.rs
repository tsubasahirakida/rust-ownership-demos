// エラー型を手で書く版
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Read(io::Error),
    Parse(ParseIntError),
    OutOfRange(u32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read(_) => write!(f, "設定ファイルを読めません"),
            ConfigError::Parse(_) => write!(f, "数値として読めません"),
            ConfigError::OutOfRange(n) => {
                write!(f, "workers は 1〜64 で指定してください（指定値: {n}）")
            }
        }
    }
}

impl Error for ConfigError {
    // 原因になったエラーを返す
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Read(e) => Some(e),
            ConfigError::Parse(e) => Some(e),
            ConfigError::OutOfRange(_) => None,
        }
    }
}

// ? が io::Error と ParseIntError を ConfigError に変換するための実装
impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Read(e)
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

fn load_workers(path: &str) -> Result<u32, ConfigError> {
    let text = fs::read_to_string(path)?; // io::Error
    let workers: u32 = text.trim().parse()?; // ParseIntError
    if !(1..=64).contains(&workers) {
        return Err(ConfigError::OutOfRange(workers));
    }
    Ok(workers)
}

// 原因を順にたどって表示する
fn print_chain(error: &dyn Error) {
    println!("エラー: {error}");
    let mut cause = error.source();
    while let Some(e) = cause {
        println!("  原因: {e}");
        cause = e.source();
    }
}

fn main() {
    for path in [
        "config/ok.txt",
        "config/missing.txt",
        "config/not_number.txt",
        "config/too_big.txt",
    ] {
        println!("== {path}");
        match load_workers(path) {
            Ok(workers) => println!("workers = {workers}"),
            Err(e) => print_chain(&e),
        }
    }

    // 種類ごとに扱いを変える：ファイルがないときだけ既定値を使う
    let workers = match load_workers("config/missing.txt") {
        Ok(n) => n,
        Err(ConfigError::Read(e)) if e.kind() == io::ErrorKind::NotFound => 4,
        Err(e) => {
            print_chain(&e);
            return;
        }
    };
    println!("ファイルがないので既定値: {workers}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_errors() {
        assert_eq!(load_workers("config/ok.txt").unwrap(), 4);
        assert!(matches!(
            load_workers("config/missing.txt"),
            Err(ConfigError::Read(_))
        ));
        assert!(matches!(
            load_workers("config/not_number.txt"),
            Err(ConfigError::Parse(_))
        ));
        assert!(matches!(
            load_workers("config/too_big.txt"),
            Err(ConfigError::OutOfRange(100))
        ));
    }
}
