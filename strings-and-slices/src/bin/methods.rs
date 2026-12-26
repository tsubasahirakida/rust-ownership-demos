fn main() -> Result<(), std::num::ParseIntError> {
    let line = "  id=42, name=aoi  ";
    let trimmed = line.trim();
    println!("[{trimmed}]");

    for part in trimmed.split(',') {
        println!("part=[{}]", part.trim());
    }

    println!("{}", trimmed.contains("name"));
    println!("{}", trimmed.starts_with("id="));
    println!("{:?}", trimmed.find("name"));
    println!("{}", trimmed.replace("aoi", "ren"));
    println!("{}", "Aoi".to_uppercase());

    let id: u32 = "42".parse()?;
    println!("{}", id + 1);

    for row in "a\nb".lines() {
        print!("<{row}>");
    }
    println!();

    for byte in "é".bytes() {
        print!("{byte} ");
    }
    println!();

    let mut report = String::new();
    println!("{}", report.is_empty());
    report.push_str("件数");
    report.push(':');
    let report = format!("{report} {id}");
    println!("{report}");
    Ok(())
}
