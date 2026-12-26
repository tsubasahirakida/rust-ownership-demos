use std::ffi::{CStr, CString, NulError, c_char};

// C の関数の宣言。型が C 側と合っていることは、書いた人が保証する
unsafe extern "C" {
    // C の標準ライブラリの abs。i32::MIN を渡してはいけないので unsafe のまま
    fn abs(value: i32) -> i32;

    // c/textstats.h の関数
    fn count_words(text: *const c_char) -> usize;
    fn sum_i32(values: *const i32, len: usize) -> i64;
    safe fn textstats_version() -> *const c_char;
}

// ここから下が、安全な API で包んだ関数
fn word_count(text: &str) -> Result<usize, NulError> {
    let c_text = CString::new(text)?; // 末尾に NUL を付けた複製を作る
    // SAFETY: c_text は NUL 終端で、呼び出しの間生きている。C 側は読むだけ
    Ok(unsafe { count_words(c_text.as_ptr()) })
}

fn sum(values: &[i32]) -> i64 {
    // SAFETY: ポインタと長さは同じスライスから取っている。C 側は読むだけ
    unsafe { sum_i32(values.as_ptr(), values.len()) }
}

fn version() -> &'static str {
    // SAFETY: textstats_version は、NUL 終端の文字列リテラルを返す
    let text = unsafe { CStr::from_ptr(textstats_version()) };
    text.to_str().expect("版の文字列は ASCII")
}

fn main() -> Result<(), NulError> {
    // SAFETY: 引数は i32::MIN ではない
    println!("abs(-3) = {}", unsafe { abs(-3) });
    println!("単語数 = {}", word_count("memory safety in Rust")?);
    println!("合計 = {}", sum(&[72, 85, 90]));
    println!("版 = {}", version());

    match word_count("a\0b") {
        Ok(count) => println!("単語数 = {count}"),
        Err(error) => println!("C に渡せない: {error}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_c_functions() {
        assert_eq!(word_count("a b  c"), Ok(3));
        assert_eq!(sum(&[]), 0);
        assert_eq!(version(), "0.1.0");
    }

    #[test]
    fn interior_nul_is_rejected() {
        assert!(word_count("a\0b").is_err());
    }
}
