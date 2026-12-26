use std::ffi::{CStr, c_char};

/// 2つの点を足す。あふれる場合は最大値にする
// SAFETY: score_add という名前の関数は、ほかにない
#[unsafe(no_mangle)]
pub extern "C" fn score_add(left: u32, right: u32) -> u32 {
    left.saturating_add(right)
}

/// UTF-8 の文字数を返す。`text` が NULL なら 0
///
/// # Safety
///
/// `text` は NULL か、NUL で終わる文字列を指すこと
// SAFETY: score_count_chars という名前の関数は、ほかにない
#[unsafe(no_mangle)]
pub unsafe extern "C" fn score_count_chars(text: *const c_char) -> usize {
    if text.is_null() {
        return 0;
    }
    // SAFETY: NULL でないことは上で確かめた。NUL 終端は呼び出し側が保証する
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_and_saturates() {
        assert_eq!(score_add(72, 85), 157);
        assert_eq!(score_add(u32::MAX, 1), u32::MAX);
    }

    #[test]
    fn counts_characters() {
        // SAFETY: c"..." は NUL 終端の文字列
        assert_eq!(unsafe { score_count_chars(c"所有権".as_ptr()) }, 3);
        // SAFETY: NULL は許している
        assert_eq!(unsafe { score_count_chars(std::ptr::null()) }, 0);
    }
}
