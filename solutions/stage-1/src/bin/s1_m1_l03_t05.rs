fn main() {
    let ping_1: u32 = 18;
    let ping_2: u32 = 25;
    let ping_3: u32 = 31;
    let limit_ms: f64 = 30.0;

    let sum_ms = ping_1 + ping_2 + ping_3;
    let avg_int = sum_ms / 3;
    let avg_exact = sum_ms as f64 / 3.0;
    let headroom = limit_ms - avg_exact;

    println!("Сумма: {sum_ms} мс");
    println!("Среднее (целое): {avg_int} мс");
    println!("Среднее (точно): {avg_exact:.2} мс");
    println!("Запас до лимита: {headroom:.2} мс");
}
