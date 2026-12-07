use std::io;

fn reached_limit(delay: u32, limit: u32) -> bool {
    delay >= limit
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut delay: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let limit: u32 = input.trim().parse().unwrap();

    let mut steps: u32 = 0;
    let final_delay = loop {
        if reached_limit(delay, limit) {
            break delay;
        }
        delay *= 2;
        steps += 1;
    };

    println!("Итоговая задержка: {final_delay} мс");
    println!("Шагов: {steps}");
    println!("Достигнут предел: {}", reached_limit(final_delay, limit));
}
