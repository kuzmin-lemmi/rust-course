fn main() {
    let mut pending: u32 = 135;
    let batch: u32 = 30;
    let mut ticks: u32 = 0;
    let mut last_batch: u32 = 0;

    while pending > 0 {
        let taken = if pending >= batch { batch } else { pending };
        pending -= taken;
        last_batch = taken;
        ticks += 1;
    }

    println!("Тактов обработки: {ticks}");
    println!("Последняя пачка: {last_batch}");
    println!("Осталось в очереди: {pending}");
}
