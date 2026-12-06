use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let status_code: u16 = input.trim().parse().unwrap();

    let status_class = status_code / 100;

    let category = if status_class == 2 {
        "2xx Успех"
    } else if status_class == 3 {
        "3xx Редирект"
    } else if status_class == 4 {
        "4xx Ошибка клиента"
    } else if status_class == 5 {
        "5xx Ошибка сервера"
    } else {
        "Неизвестный код"
    };

    let should_retry = status_code == 429 || status_class == 5;
    let retry_delay_ms: u32 = if status_code == 429 {
        5_000
    } else if should_retry {
        1_500
    } else {
        0
    };

    println!("Код: {status_code}");
    println!("Категория: {category}");
    println!("Повторить запрос: {should_retry}");
    println!("Пауза перед повтором: {retry_delay_ms} мс");
}
