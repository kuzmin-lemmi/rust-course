use std::io;

#[allow(clippy::manual_swap)]
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut primary_port: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let mut backup_port: i32 = input.trim().parse().unwrap();

    println!("До: primary={primary_port}, backup={backup_port}");

    let temp = primary_port;
    primary_port = backup_port;
    backup_port = temp;

    println!("После: primary={primary_port}, backup={backup_port}");
}
