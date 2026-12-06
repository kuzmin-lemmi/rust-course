use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let node_id: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let region: char = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let temp_c: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let load_pct: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let maintenance: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let error_code: u16 = input.trim().parse().unwrap();

    let is_overheated = temp_c >= 75.0;
    let is_overloaded = load_pct > 80;
    let alert_active = !maintenance && (is_overheated || is_overloaded);
    let region_valid = region.is_uppercase();

    println!("Узел: #{node_id:04} [{region}] (валидный регион: {region_valid})");
    println!("|{:^10}|{:>8}|{:>8}|", "Параметр", "Значение", "Код");
    println!("|{:<10}|{:>6.1} C|{:>8}|", "Темп.", temp_c, "-");
    println!("|{:<10}|{:>7}%|{:>8X}|", "Нагрузка", load_pct, error_code);
    println!("Тревога: {alert_active}");
}
