use std::io;

/// Вычисляет скорость загрузки в Мбит/с (1 байт = 8 бит).
/// При нулевых или отрицательных входных данных возвращает 0.0.
fn download_speed_mbps(megabytes: f64, seconds: f64) -> f64 {
    if megabytes <= 0.0 || seconds <= 0.0 {
        return 0.0;
    }

    (megabytes * 8.0) / seconds
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let megabytes: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let seconds: f64 = input.trim().parse().unwrap();

    println!(
        "Скорость: {:.2} Мбит/с",
        download_speed_mbps(megabytes, seconds)
    );
}
