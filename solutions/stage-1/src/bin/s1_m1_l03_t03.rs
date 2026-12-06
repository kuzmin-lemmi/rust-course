fn main() {
    let total_seconds: u32 = 9_385;

    let hours = total_seconds / 3600;
    let remaining = total_seconds % 3600;
    let minutes = remaining / 60;
    let seconds = remaining % 60;

    println!("Всего секунд: {total_seconds}");
    println!("Аптайм: {hours} ч {minutes} мин {seconds} сек");
}
