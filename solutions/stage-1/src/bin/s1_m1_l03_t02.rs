use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let total_bytes: u64 = input.trim().parse().unwrap();

    let kilobytes = total_bytes / 1024;
    let full_megabytes = total_bytes / (1024 * 1024);
    let exact_megabytes = total_bytes as f64 / (1024.0 * 1024.0);

    println!("Байт: {total_bytes}");
    println!("Килобайт: {kilobytes}");
    println!("Полных МБ: {full_megabytes}");
    println!("Точно МБ: {exact_megabytes:.2}");
}
