use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let attempts: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let base_ms: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let max_ms: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let budget_ms: u32 = input.trim().parse().unwrap();

    let mut delay = if base_ms > max_ms { max_ms } else { base_ms };
    let mut total: u32 = 0;
    let mut done_attempts: u32 = 0;

    for _ in 0..attempts {
        if total + delay > budget_ms {
            break;
        }
        total += delay;
        done_attempts += 1;
        let doubled = delay.saturating_mul(2);
        delay = if doubled > max_ms { max_ms } else { doubled };
    }

    println!("Выполнено попыток: {done_attempts}");
    println!("Потрачено времени: {total} мс");
    println!("Остаток бюджета: {} мс", budget_ms - total);
}
