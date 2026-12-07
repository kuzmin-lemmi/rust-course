use std::io;

fn main() {
    let mut readings = [0_i32; 6];
    let mut input = String::new();

    for slot in &mut readings {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        *slot = input.trim().parse().unwrap();
    }

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let threshold: i32 = input.trim().parse().unwrap();

    let mut sum: i32 = 0;
    let mut min_val = readings[0];
    let mut max_val = readings[0];
    let mut over_count: u32 = 0;

    for val in readings {
        sum += val;
        if val < min_val {
            min_val = val;
        }
        if val > max_val {
            max_val = val;
        }
        if val > threshold {
            over_count += 1;
        }
    }

    println!("Сумма: {sum}");
    println!("Минимум: {min_val}, максимум: {max_val}");
    println!("Выше порога: {over_count}");
}
