use std::num::ParseIntError;

// let n = s.parse::<u32>()?; を match に開いた版
#[allow(clippy::question_mark, clippy::useless_conversion)] // 比較のために開いて書く
fn double_long(s: &str) -> Result<u32, ParseIntError> {
    let n = match s.parse::<u32>() {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)),
    };
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double_long("21"));
    println!("{:?}", double_long("abc"));
}
