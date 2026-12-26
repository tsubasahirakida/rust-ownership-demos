// 子から親への参照を Weak にすると、解放される
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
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
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn parent_name(child: &Node) -> &'static str {
    match child.parent.borrow().upgrade() {
        Some(parent) => parent.name,
        None => "（いない）",
    }
}

fn main() {
    let child = node("子");
    {
        let parent = node("親");
        parent.children.borrow_mut().push(Rc::clone(&child));
        *child.parent.borrow_mut() = Rc::downgrade(&parent);
        println!(
            "親の strong={}, weak={}",
            Rc::strong_count(&parent),
            Rc::weak_count(&parent)
        );
        println!("子から見た親: {}", parent_name(&child));
    }
    println!("子から見た親: {}", parent_name(&child));
}
