use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let ch: char = input.trim().parse().unwrap();

    println!(
        "{ch} | цифра: {} | буква: {} | UTF-8: {} | U+{:04X}",
        ch.is_ascii_digit(),
        ch.is_alphabetic(),
        ch.len_utf8(),
        ch as u32
    );
}
