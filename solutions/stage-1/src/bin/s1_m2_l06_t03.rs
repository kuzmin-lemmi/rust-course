use std::io::{self, Read};

fn is_valid_tag(tag: &str) -> bool {
    let count = tag.chars().count();
    if !(3..=10).contains(&count) || !tag.starts_with('#') {
        return false;
    }

    for (idx, ch) in tag.chars().enumerate() {
        if idx == 0 {
            continue;
        }
        if !(ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_') {
            return false;
        }
    }

    true
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let tag = input.trim();

    if is_valid_tag(tag) {
        println!("VALID");
    } else {
        println!("INVALID");
    }
}
