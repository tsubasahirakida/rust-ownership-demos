// 破棄されるときに名前を表示する型
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop: {}", self.0);
    }
}

fn take(value: Noisy) {
    println!("  take が {} を受け取った", value.0);
}

fn make(name: &'static str) -> Noisy {
    let value = Noisy(name);
    println!("  make が {name} を返す");
    value
}

fn main() {
    println!("== 宣言の逆順 ==");
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        println!("  ブロックの終わり");
    }

    println!("== 関数に渡す ==");
    {
        let c = Noisy("c");
        take(c);
        println!("  take から戻った");
    }

    println!("== 戻り値で受け取る ==");
    {
        let d = make("d");
        println!("  呼び出し元で {} を持っている", d.0);
    }

    println!("== 早く破棄する ==");
    {
        let e = Noisy("e");
        drop(e);
        println!("  drop(e) の後");
    }

    println!("== 代入で上書きする ==");
    {
        let mut f = Noisy("f1");
        println!("  {} を持っている", f.0);
        f = Noisy("f2");
        println!("  代入の後は {}", f.0);
    }

    println!("== _ と _g の違い ==");
    {
        let _ = Noisy("束縛しない");
        let _g = Noisy("_g に束縛");
        println!("  ブロックの終わり");
    }
}
