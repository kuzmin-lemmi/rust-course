use std::io;

fn check_temp(raw: i32, offset: i32, limit: i32) -> (i32, bool) {
    let calibrated = raw + offset;
    (calibrated, calibrated <= limit)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let raw: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let offset: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let limit: i32 = input.trim().parse().unwrap();

    let (temp, ok) = check_temp(raw, offset, limit);
    println!("Температура: {temp} C");
    println!("В норме: {ok}");
}
