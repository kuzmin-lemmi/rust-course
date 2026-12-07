use std::io;

fn delta((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> (f64, f64) {
    (x2 - x1, y2 - y1)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let x1: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let y1: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let x2: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let y2: f64 = input.trim().parse().unwrap();

    let (dx, dy) = delta((x1, y1), (x2, y2));
    let manhattan = dx.abs() + dy.abs();

    println!("Смещение: ({dx:.1}, {dy:.1})");
    println!("Манхэттенское расстояние: {manhattan:.1}");
}
