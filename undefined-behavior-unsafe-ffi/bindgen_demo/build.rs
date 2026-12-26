// C のヘッダから Rust の宣言を生成し、OUT_DIR に書き出す
fn main() {
    println!("cargo::rerun-if-changed=../c/textstats.h");
    let out = std::env::var("OUT_DIR").expect("cargo が設定する");
    bindgen::Builder::default()
        .header("../c/textstats.h")
        .allowlist_function("count_words|sum_i32|textstats_version")
        .generate()
        .expect("宣言を生成できる")
        .write_to_file(format!("{out}/bindings.rs"))
        .expect("書き込める");
}
