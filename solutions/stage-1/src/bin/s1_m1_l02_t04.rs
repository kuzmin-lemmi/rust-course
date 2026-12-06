use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let token = input.trim();
    let token = token.len();
    let token = token + 4;

    println!("Итоговая длина: {token}");
}
