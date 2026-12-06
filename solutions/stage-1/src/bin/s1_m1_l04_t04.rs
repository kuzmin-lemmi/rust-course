use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let device_id: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let status_code: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let flags: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let voltage: f64 = input.trim().parse().unwrap();

    println!("Устройство: DEV-{device_id:04}");
    println!("Статус: {status_code:#X} ({status_code:04x})");
    println!("Флаги: {flags:08b}");
    println!("Напряжение: {voltage:.2} В");
}
