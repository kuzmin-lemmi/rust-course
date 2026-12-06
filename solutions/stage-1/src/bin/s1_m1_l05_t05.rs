fn main() {
    let raw_millivolts: u32 = 3_340;
    let offset_mv: i32 = -40;
    let max_volts: f64 = 3.60;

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
