use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let raw_millivolts: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let offset_mv: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let max_volts: f64 = input.trim().parse().unwrap();

    let voltage = {
        let adjusted_mv = raw_millivolts as i32 + offset_mv;
        adjusted_mv as f64 / 1000.0
    };

    let status_ok = {
        let above_min = voltage >= 3.00;
        let below_max = voltage <= max_volts;
        above_min && below_max
    };

    let margin_mv = {
        let max_mv = (max_volts * 1000.0) as i32;
        let current_mv = raw_millivolts as i32 + offset_mv;
        max_mv - current_mv
    };

    println!("Напряжение: {voltage:.2} В");
    println!("В норме: {status_ok}");
    println!("Запас до порога: {margin_mv} мВ");
}
