fn main() {
    let payload_bytes: u32 = {
        let header = 64;
        let body = 512;
        header + body
    };

    let total_packets = {
        println!("Блок расчёта завершён");
        payload_bytes / 64
    };

    println!("Байт: {payload_bytes}");
    println!("Пакетов: {total_packets}");
}
