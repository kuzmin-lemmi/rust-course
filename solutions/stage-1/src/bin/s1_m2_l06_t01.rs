use std::io::{self, Read};

fn text_stats(s: &str) -> (usize, usize) {
    (s.len(), s.chars().count())
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim();

    let (bytes, chars) = text_stats(s);
    println!("{bytes} {chars}");
}
