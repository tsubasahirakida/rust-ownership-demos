// src/lib.rs から C のヘッダを生成して target/ に書き出す
fn main() {
    println!("cargo::rerun-if-changed=src/lib.rs");
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo が設定する");
    cbindgen::Builder::new()
        .with_crate(&dir)
        .with_language(cbindgen::Language::C)
        .generate()
        .expect("ヘッダを生成できる")
        .write_to_file(format!("{dir}/target/generated.h"));
}
