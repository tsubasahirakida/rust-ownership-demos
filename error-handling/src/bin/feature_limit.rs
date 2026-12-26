// 外から来るデータの上限超えを、Result で扱う例（説明用に単純化したもの）
use thiserror::Error;

const LIMIT: usize = 200;

#[derive(Debug, Error)]
#[error("特徴量が多すぎます（{count} 件、上限 {LIMIT} 件）")]
struct TooManyFeatures {
    count: usize,
}

fn load_features(count: usize) -> Result<Vec<String>, TooManyFeatures> {
    if count > LIMIT {
        return Err(TooManyFeatures { count });
    }
    Ok((0..count).map(|i| format!("feature_{i}")).collect())
}

fn main() {
    let mut current = load_features(60).expect("60 は上限より小さい定数");

    // 外から来た新しい設定。1つ目の引数で件数、2つ目で扱い方を変えられる
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(260);

    if args.next().as_deref() == Some("unwrap") {
        current = load_features(count).unwrap(); // Err なら panic
    } else {
        match load_features(count) {
            Ok(new) => current = new,
            Err(e) => eprintln!("{e}。前の設定を使い続けます"),
        }
    }
    println!("使っている特徴量: {} 件", current.len());
}
