use std::io::{self, Read};

fn print_command_kind(raw: &str) {
    let cmd = raw.trim();
    if cmd.is_empty() {
        println!("EMPTY");
    } else if cmd.starts_with("GET ") {
        println!("READ");
    } else if cmd.starts_with("SET ") {
        println!("WRITE");
    } else if cmd.starts_with("DEL ") {
        println!("DELETE");
    } else {
        println!("UNKNOWN");
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    print_command_kind(&input);
}
