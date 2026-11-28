use std::env;

fn main() {
    let args = env::args();
    let name = "Pepe";
    println!("Hello, world!");
    println!("Hello, {name}!");
    println!("Hello, {args:?}!");

    let first: Option<String> = env::args().nth(1);

    if first.is_some() {
        println!("Hello, {}!", first.unwrap());
    }
}
