use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let temp_c: i32 = input.trim().parse().unwrap();

    let zone = if temp_c >= 95 {
        "критический перегрев"
    } else if temp_c >= 80 {
        "горячий"
    } else if temp_c >= 45 {
        "норма"
    } else {
        "холодный"
    };

    let fan_pct: u8 = if temp_c >= 95 {
        100
    } else if temp_c >= 80 {
        85
    } else if temp_c >= 45 {
        50
    } else {
        25
    };

    let throttle = temp_c >= 95;

    println!("Температура: {temp_c} C");
    println!("Зона: {zone}");
    println!("Кулер: {fan_pct}%");
    println!("Троттлинг: {throttle}");
}
