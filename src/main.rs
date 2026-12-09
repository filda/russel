mod sort;

use std::env;

fn main() {
    let args = env::args();
    let name = "Pepe";

    println!("Hello, {name}!");
    println!("Hello, {args:?}!");

    let first: Option<String> = env::args().nth(1);

    if let Some(first_value) = first {
        println!("Hello, {first_value}!");
    } else {
        println!("Hello, world!");
    }

    println!("------------------");

    let names: Vec<String> = env::args().skip(1).collect();

    println!("{}", hello_multi(&names));

    match env::args().count() {
        1 => {
            println!("Without argument");
        }
        2 => {
            println!("With name");
        }
        _ => {
            println!("Multi-call");
        }
    }

    let sorted = sort::sort_bubble(vec![5]);
    println!("{sorted:?}");
}

fn hello_multi(names: &[String]) -> String {
    format!("Hello, {}!", names.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let names = vec!["Jarmila".to_string(), "Hynek".to_string()];
        assert_eq!(hello_multi(&names), "Hello, Jarmila, Hynek!");
    }
}

#[test]
fn test_multi() {
    let names = vec!["Jarmila".to_string(), "Hynek".to_string()];
    assert_eq!(hello_multi(&names), "Hello, Jarmila, Hynek!");
}
