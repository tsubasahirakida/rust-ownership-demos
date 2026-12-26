struct User {
    age: u32,
}

fn find_user(id: u32) -> Option<User> {
    if id == 1 {
        return Some(User { age: 30 });
    }
    None
}

fn main() {
    let user = find_user(2);
    println!("age = {}", user.age); // None かどうかを調べていない
}
