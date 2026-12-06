use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let total_seconds: u32 = input.trim().parse().unwrap();

    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    println!("Всего секунд: {total_seconds}");
    println!("Аптайм: {hours} ч {minutes} мин {seconds} сек");
}
