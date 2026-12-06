use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let last_id: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let countdown: u32 = input.trim().parse().unwrap();

    let mut work_count: u32 = 0;
    let mut work_sum: u32 = 0;

    for id in 1..=last_id {
        if id % 4 == 0 {
            continue;
        }
        work_count += 1;
        work_sum += id;
    }

    println!("Рабочих пакетов: {work_count}");
    println!("Сумма ID: {work_sum}");

    for sec in (1..=countdown).rev() {
        println!("Запуск через {sec}...");
    }
}
