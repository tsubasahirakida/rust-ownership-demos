struct User {
    name: String,
    age: u32,
}

fn print_user(user: User) {
    println!("{} ({})", user.name, user.age);
}

fn main() {
    let user = User {
        name: String::from("Aoi"),
        age: 30,
    };
    let name = user.name;
    println!("{name} {}", user.age);
    print_user(user);
}
