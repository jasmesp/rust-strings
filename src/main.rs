#![allow(unused_parens)]

use std::io::stdin;

fn string_concat(x: String, y: String) -> std::io::Result<()> {
    let mut newString = String::new();

    newString = String::clone_from(&mut self, x);
    println!("{}", newString);
    return Ok();
}

fn main() -> std::io::Result<()> {
    println!("Hello, world!");
    let mut x = String::new();
    println!("karina!");
    stdin().read_line(&mut x)?;
    println!("x: {}", x);
    if (x.contains(("winter"))) {
        println!("o yah thur bud");
    } else {
        println!("no, try minjeong!");
    }
    string_concat("pretty", "irene");
    return Ok(());
}
