// コンパイルは通るが、警告が出る例
fn save(price: u32) -> Result<(), String> {
    if price == 0 {
        return Err("0円は保存できません".to_string());
    }
    Ok(())
}

fn main() {
    save(0);
}
