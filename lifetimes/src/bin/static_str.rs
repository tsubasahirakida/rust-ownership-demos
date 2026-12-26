// 'static はプログラムの終わりまで有効な参照
const SERVICE: &str = "todo-api";

// 文字列リテラルしか返さないので、引数がなくても 'static で返せる
fn status_label(code: u16) -> &'static str {
    match code {
        200..=299 => "成功",
        400..=499 => "リクエストの誤り",
        500..=599 => "サーバーの失敗",
        _ => "その他",
    }
}

fn main() {
    let label;
    {
        let code = 404;
        label = status_label(code);
    }
    println!("{SERVICE}: {label}");
}
