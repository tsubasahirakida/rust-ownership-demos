struct User {
    age: u32,
}

// 見つからなければ None を返す
fn find_user(id: u32) -> Option<User> {
    if id == 1 {
        return Some(User { age: 30 });
    }
    None
}

fn main() {
    for id in [1, 2] {
        match find_user(id) {
            Some(user) => println!("id {id}: age = {}", user.age),
            None => println!("id {id}: 見つからない"),
        }
    }
}
