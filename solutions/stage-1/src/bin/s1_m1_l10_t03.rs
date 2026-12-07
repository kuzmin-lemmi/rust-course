use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: u32 = input.trim().parse().unwrap();

    let mut total_errors: u32 = 0;
    let mut current_streak: u32 = 0;
    let mut max_streak: u32 = 0;

    for _ in 0..n {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let code: u16 = input.trim().parse().unwrap();

        if code >= 500 {
            total_errors += 1;
            current_streak += 1;
            if current_streak > max_streak {
                max_streak = current_streak;
            }
        } else {
            current_streak = 0;
        }
    }

    println!("Всего сбоев: {total_errors}");
    println!("Макс. серия сбоев: {max_streak}");
    println!("Авария: {}", max_streak >= 3);
}
