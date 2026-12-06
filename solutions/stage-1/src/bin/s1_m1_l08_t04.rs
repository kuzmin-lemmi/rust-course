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
    println!("0 попыток: {} мс", total_backoff_ms(0, 100, 1_000));
    println!("3 попытки: {} мс", total_backoff_ms(3, 100, 1_000));
    println!("5 попыток: {} мс", total_backoff_ms(5, 200, 500));
}
