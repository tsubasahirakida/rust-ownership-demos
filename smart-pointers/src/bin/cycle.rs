// 親と子が Rc で互いを持つと、解放されない（リーク）
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    name: &'static str,
    parent: RefCell<Option<Rc<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop: {}", self.name);
    }
}

fn node(name: &'static str) -> Rc<Node> {
    Rc::new(Node {
        name,
        parent: RefCell::new(None),
        children: RefCell::new(Vec::new()),
    })
}

fn main() {
    {
        let child = node("子");
        let parent = node("親");
        parent.children.borrow_mut().push(Rc::clone(&child));
        *child.parent.borrow_mut() = Some(Rc::clone(&parent));
        println!(
            "親のカウント {}、子のカウント {}",
            Rc::strong_count(&parent),
            Rc::strong_count(&child)
        );
    }
    println!("スコープを抜けた（drop は表示されない）");
}
