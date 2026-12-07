use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut load: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let target: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let max_steps: u32 = input.trim().parse().unwrap();

    let mut steps: u32 = 0;
    while load > target && steps < max_steps {
        if load.is_multiple_of(2) {
            load /= 2;
        } else {
            load = load.saturating_sub(15);
        }
        steps += 1;
    }

    println!("Шагов: {steps}");
    println!("Итоговая нагрузка: {load}");
    println!("Стабилизирован: {}", load <= target);
}
