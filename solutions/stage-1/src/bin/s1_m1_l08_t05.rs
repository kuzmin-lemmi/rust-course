use std::io;

/// Проверяет, находится ли узел в полностью здоровом состоянии.
fn is_node_healthy(cpu_pct: u8, temp_c: i32, errors: u32) -> bool {
    cpu_pct < 85 && temp_c < 80 && errors == 0
}

/// Возвращает код уровня тревоги: 'C' (критический), 'W' (предупреждение) или 'O' (норма).
fn alert_level(cpu_pct: u8, temp_c: i32, errors: u32) -> char {
    if temp_c >= 90 || errors >= 5 {
        return 'C';
    }
    if !is_node_healthy(cpu_pct, temp_c, errors) {
        return 'W';
    }
    'O'
}

/// Печатает отформатированную строку состояния узла.
fn print_node_status(id: u16, cpu_pct: u8, temp_c: i32, errors: u32) {
    let healthy = is_node_healthy(cpu_pct, temp_c, errors);
    let level = alert_level(cpu_pct, temp_c, errors);
    println!(
        "#{id:04} | [{level}] | healthy={healthy:<5} | cpu={cpu_pct:>3}% | temp={temp_c:>2} C"
    );
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let id: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let cpu_pct: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let temp_c: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let errors: u32 = input.trim().parse().unwrap();

    print_node_status(id, cpu_pct, temp_c, errors);
}
