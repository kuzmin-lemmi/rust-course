fn main() {
    let target_mb: u32 = 500;
    let mut current_mb: u32 = 16;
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
