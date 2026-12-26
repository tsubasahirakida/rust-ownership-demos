use std::ffi::{CString, c_char};

unsafe extern "C" {
    fn puts(text: *const c_char) -> i32;
}

fn main() {
    let pointer = CString::new("hello").expect("NUL はない").as_ptr();
    // pointer の指す先は、上の行の終わりで解放されている(わざと誤った例)
    unsafe {
        puts(pointer);
    }
}
