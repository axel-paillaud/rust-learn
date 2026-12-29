fn main() {
    let mut s = String::from("hello");

    change(&s);
}

fn change(s: &mut String) {
    s.push_str(", world");
}

