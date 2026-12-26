// 参照を持たず、所有する型で持って返す
struct Request {
    method: String,
    path: String,
}

fn parse(line: &str) -> Request {
    let mut parts = line.split_whitespace();
    Request {
        method: parts.next().unwrap_or("").to_string(),
        path: parts.next().unwrap_or("").to_string(),
    }
}

fn make_request() -> Request {
    let line = String::from("GET /users HTTP/1.1");
    parse(&line)
} // line はここで消えるが、Request は自分の String を持つ

fn main() {
    let request = make_request();
    println!("{} {}", request.method, request.path);
}
