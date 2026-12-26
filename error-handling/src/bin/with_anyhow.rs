// anyhow で文脈を足しながら返す版
use std::fs;

use anyhow::{Context, Result, bail};

fn load_workers(path: &str) -> Result<u32> {
    let text = fs::read_to_string(path).with_context(|| format!("{path} を読めません"))?;
    let workers: u32 = text
        .trim()
        .parse()
        .with_context(|| format!("{path} が数値ではありません"))?;
    if !(1..=64).contains(&workers) {
        bail!("workers は 1〜64 で指定してください（指定値: {workers}）");
    }
    Ok(workers)
}

fn start(path: &str) -> Result<()> {
    let workers = load_workers(path).context("起動の準備に失敗しました")?;
    println!("workers = {workers} で起動します");
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config/ok.txt".to_string());

    if let Err(e) = start(&path) {
        println!("--- {{}}");
        println!("{e}");
        println!("--- {{:#}}");
        println!("{e:#}");
    }
    // main が Err を返すと {:?} の形で表示される
    start(&path)?;
    Ok(())
}
