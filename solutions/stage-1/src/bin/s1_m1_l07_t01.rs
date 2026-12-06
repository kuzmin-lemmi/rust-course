fn main() {
    let mut n: u32 = 1;
    let first_over_20 = loop {
        if n * n > 20 {
            break n;
        }
        n += 1;
    };

    let mut sum_1_to_6: u32 = 0;
    for i in 1..=6 {
        sum_1_to_6 += i;
    }

    println!("Первое число (n*n > 20): {first_over_20}");
    println!("Сумма от 1 до 6: {sum_1_to_6}");
}
