use std::fs;

#[derive(Debug)]
enum ConfigError {
    OutOfRange(u32),
}

fn load_workers(path: &str) -> Result<u32, ConfigError> {
    let text = fs::read_to_string(path)?;
    let workers = text.len() as u32;
    if workers > 64 {
        return Err(ConfigError::OutOfRange(workers));
    }
    Ok(workers)
}

fn main() {
    println!("{:?}", load_workers("config/ok.txt"));
}
