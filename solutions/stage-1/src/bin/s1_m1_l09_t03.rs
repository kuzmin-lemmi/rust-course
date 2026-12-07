use std::io;

fn is_valid_port(port: u32) -> bool {
    (1..=65_535).contains(&port)
}

fn classify_port(port: u32) -> char {
    if !is_valid_port(port) {
        'I'
    } else if port <= 1_023 {
        'S'
    } else if port <= 49_151 {
        'U'
    } else {
        'D'
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let port: u32 = input.trim().parse().unwrap();

    let valid = is_valid_port(port);
    let class = classify_port(port);

    println!("Порт {port}: валиден={valid}, класс={class}");
}
