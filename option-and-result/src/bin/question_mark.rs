use std::num::ParseIntError;

// ? を使う版
fn double(s: &str) -> Result<u32, ParseIntError> {
    let n = s.parse::<u32>()?;
    Ok(n * 2)
}

// ? を match に開いた版。上とほぼ同じ意味
#[allow(clippy::question_mark, clippy::useless_conversion)] // 比較のために開いて書く
fn double_long(s: &str) -> Result<u32, ParseIntError> {
    let n = match s.parse::<u32>() {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)),
    };
    Ok(n * 2)
}

fn main() {
    println!("{:?} {:?}", double("21"), double_long("21"));
    println!("{:?}", double("abc"));
    println!("{:?}", double_long("abc"));
}
