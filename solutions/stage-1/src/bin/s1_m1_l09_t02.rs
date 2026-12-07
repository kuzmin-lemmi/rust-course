use std::io;

fn is_high_load(cpu_pct: u8, retries: u32) -> bool {
    cpu_pct >= 80 || retries >= 3
}

fn calc_cooldown_ms(retries: u32) -> u32 {
    retries * 250
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let cpu_pct: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let retries: u32 = input.trim().parse().unwrap();

    let high = is_high_load(cpu_pct, retries);
    let cooldown = calc_cooldown_ms(retries);

    println!("Высокая нагрузка: {high}");
    println!("Пауза: {cooldown} мс");
}
