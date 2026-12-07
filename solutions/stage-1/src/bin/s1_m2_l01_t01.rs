use std::io;

fn normalize_pair(a: i32, b: i32) -> (i32, i32) {
    if a <= b { (a, b) } else { (b, a) }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let a: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let b: i32 = input.trim().parse().unwrap();

    let (min_val, max_val) = normalize_pair(a, b);
    println!("Минимум: {min_val}");
    println!("Максимум: {max_val}");
    println!("Разброс: {}", max_val - min_val);
}
