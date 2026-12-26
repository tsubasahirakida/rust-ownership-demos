#[derive(Clone, Copy)]
struct Tag {
    label: String,
}

fn main() {
    let tag = Tag {
        label: String::from("urgent"),
    };
    println!("{}", tag.label);
}
