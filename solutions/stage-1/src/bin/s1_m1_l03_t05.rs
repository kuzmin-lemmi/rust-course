use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let ping_1: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let ping_2: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let ping_3: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let limit_ms: f64 = input.trim().parse().unwrap();

    let sum_ms = ping_1 + ping_2 + ping_3;
    let avg_int = sum_ms / 3;
    let avg_exact = sum_ms as f64 / 3.0;
    let headroom = limit_ms - avg_exact;

    println!("Сумма: {sum_ms} мс");
    println!("Среднее (целое): {avg_int} мс");
    println!("Среднее (точно): {avg_exact:.2} мс");
    println!("Запас до лимита: {headroom:.2} мс");
}
