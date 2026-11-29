use std::env;

fn main() {
    let args = env::args();
    let name = "Pepe";

    println!("Hello, {name}!");
    println!("Hello, {args:?}!");

    let first: Option<String> = env::args().nth(1);

    if first.is_some() {
        println!("Hello, {}!", first.unwrap());
    } else {
        println!("Hello, world!");
    }

    println!("------------------");

    let names: Vec<String> = env::args().skip(1).collect();

    println!("Hello, {}!", names.join(", "));
}
