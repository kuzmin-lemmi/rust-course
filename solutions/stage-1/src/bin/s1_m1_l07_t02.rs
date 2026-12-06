use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut current_mb: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let target_mb: u32 = input.trim().parse().unwrap();

    let mut doublings: u32 = 0;

    let buffer_mb = loop {
        if current_mb >= target_mb {
            break current_mb;
        }
        current_mb *= 2;
        doublings += 1;
    };

    println!("Подобранный буфер: {buffer_mb} МБ");
    println!("Удвоений: {doublings}");
}
