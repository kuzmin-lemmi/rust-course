use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let reading: i32 = input.trim().parse().unwrap();

    println!("Исходное: {reading}");

    let reading = reading + 4;
    let reading = reading * 3;
    let reading = reading - 12;

    println!("После калибровки: {reading}");
}
