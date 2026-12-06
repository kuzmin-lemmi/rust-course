use std::io;

/// Считает суммарную паузу (в мс) при экспоненциальном росте задержки с потолком max_ms.
fn total_backoff_ms(attempts: u32, base_ms: u32, max_ms: u32) -> u32 {
    if attempts == 0 {
        return 0;
    }

    let mut total = 0;
    let mut delay = if base_ms > max_ms { max_ms } else { base_ms };

    for _ in 0..attempts {
        total += delay;
        let doubled = delay.saturating_mul(2);
        delay = if doubled > max_ms { max_ms } else { doubled };
    }

    total
}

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

    println!(
        "Суммарная пауза: {} мс",
        total_backoff_ms(attempts, base_ms, max_ms)
    );
}
