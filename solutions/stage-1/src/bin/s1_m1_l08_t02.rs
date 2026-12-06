/// Вычисляет скорость загрузки в Мбит/с (1 байт = 8 бит).
/// При нулевых или отрицательных входных данных возвращает 0.0.
fn download_speed_mbps(megabytes: f64, seconds: f64) -> f64 {
    if megabytes <= 0.0 || seconds <= 0.0 {
        return 0.0;
    }

    (megabytes * 8.0) / seconds
}

fn main() {
    println!("Тест 1: {:.2} Мбит/с", download_speed_mbps(100.0, 8.0));
    println!("Тест 2: {:.2} Мбит/с", download_speed_mbps(25.0, 4.0));
    println!("Тест 3: {:.2} Мбит/с", download_speed_mbps(100.0, 0.0));
    println!("Тест 4: {:.2} Мбит/с", download_speed_mbps(-10.0, 5.0));
}
