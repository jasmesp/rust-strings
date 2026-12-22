#![allow(unused_parens)]

use std::{array, io::stdin, vec};

fn string_concat(x: &str, y: &str) -> String {
    let mut new_string = String::new();
    let  fuck_rust: vec::Vec<&str> = [x, y].to_vec();
    println!("{:?}", fuck_rust);
    let mut pretty_girls: String = String::new();
    for s in fuck_rust.iter() {
        pretty_girls.push_str(s);
    }
    // pretty_girls.push_str(fuck_rust[0].as_str());
    println!("{}", pretty_girls);
    new_string.push_str(x);
    new_string.push_str(y);
    println!("{}", &new_string);
    println!("new_string: {}", new_string);
    return new_string;
}

fn main() -> std::io::Result<()> {
    println!("Hello, world!");
    let mut x = String::new();
    println!("karina!");
    stdin().read_line(&mut x)?;
    println!("x: {}", x);

    if (x.contains(("winter"))) {
        println!("o yah thur bud");
    }
    if (x.contains(("rv"))) {
        println!("i love {:?}", string_concat("pretty", "irene"));
    } else {
        println!("no, try minjeong!\n");
        println!("i love {:?}", string_concat("pretty ", "minjeong"));
    }
    return Ok(());
}
