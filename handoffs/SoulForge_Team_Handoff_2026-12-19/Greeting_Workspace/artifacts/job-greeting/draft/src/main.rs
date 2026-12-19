#![forbid(unsafe_code)]
fn function0(arg0: String) -> String {
    ["Hello, ".to_owned(), arg0.clone(), "!".to_owned()].concat()
}

fn main() {
    println!("{}", [function0("SoulForge".to_owned())].concat());
}
