fn main() {
    let node_id: u16 = 7;
    let region: char = 'E';
    let temp_c: f64 = 78.46;
    let load_pct: u8 = 84;
    let maintenance = false;
    let error_code: u16 = 503;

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
