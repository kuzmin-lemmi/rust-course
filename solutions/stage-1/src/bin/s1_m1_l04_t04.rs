fn main() {
    let device_id: u16 = 42;
    let status_code: u16 = 2623;
    let flags: u8 = 45;
    let voltage: f64 = 3.3189;

    println!("Устройство: DEV-{device_id:04}");
    println!("Статус: {status_code:#X} ({status_code:04x})");
    println!("Флаги: {flags:08b}");
    println!("Напряжение: {voltage:.2} В");
}
