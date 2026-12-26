// コンパイルが通らない例：format! で組み立てた String を、SQL として渡している
fn main() {
    let title = "x'; DROP TABLE tasks; --";
    let sql = format!("SELECT id FROM tasks WHERE title = '{title}'");
    let _query = sqlx::query::<sqlx::Sqlite>(sql);
}
