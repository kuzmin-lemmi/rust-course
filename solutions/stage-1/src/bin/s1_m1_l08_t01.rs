fn square(n: u32) -> u32 {
    n * n
}

fn sum_two(a: u32, b: u32) -> u32 {
    a + b
}

fn apply_bonus(base: u32, bonus: u32) -> u32 {
    base + bonus
}

fn main() {
    println!("Квадрат: {}", square(6));
    println!("Сумма: {}", sum_two(14, 8));
    println!("С бонусом: {}", apply_bonus(100, 25));
}
