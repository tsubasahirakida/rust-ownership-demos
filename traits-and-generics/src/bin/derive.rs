use std::collections::HashMap;

// 同じ並びを derive すると、比較・複製・キーにする操作が使える
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

#[derive(Debug, Default)]
struct Settings {
    name: String,
    retries: u32,
    verbose: bool,
}

fn main() {
    let old = Version {
        major: 1,
        minor: 101,
    };
    let new = Version { major: 2, minor: 0 };

    println!("{old:?}");
    println!("等しい: {}", old == old.clone());
    // PartialOrd は、フィールドを書いた順に比べる
    println!("old < new: {}", old < new);

    let mut versions = vec![new.clone(), old.clone()];
    versions.sort(); // Ord が要る
    println!("{versions:?}");

    let mut released = HashMap::new(); // キーには Eq と Hash が要る
    released.insert(old, "2026-12-24");
    println!("{released:?}");

    // Default：文字列は空、数値は0、bool は false
    let settings = Settings {
        name: "build".to_string(),
        ..Default::default()
    };
    println!("{settings:?}");
    println!(
        "{} {} {}",
        settings.name, settings.retries, settings.verbose
    );
    println!("{:?}", Settings::default());
}
