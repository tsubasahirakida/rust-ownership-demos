// cargo build が本体をコンパイルする前に実行する。C のファイルをコンパイルしてリンクする
fn main() {
    println!("cargo::rerun-if-changed=c/textstats.c");
    println!("cargo::rerun-if-changed=c/textstats.h");
    cc::Build::new()
        .file("c/textstats.c")
        .std("c17")
        .compile("textstats");
}
