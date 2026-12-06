fn main() {
    let mut work_count: u32 = 0;
    let mut work_sum: u32 = 0;

    for id in 1..=20 {
        if id % 4 == 0 {
            continue;
        }
        work_count += 1;
        work_sum += id;
    }

    println!("Рабочих пакетов: {work_count}");
    println!("Сумма ID: {work_sum}");

    for sec in (1..=3).rev() {
        println!("Запуск через {sec}...");
    }
}
