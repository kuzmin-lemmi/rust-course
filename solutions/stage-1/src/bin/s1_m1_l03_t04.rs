use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let brightness: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let packet_id: u8 = input.trim().parse().unwrap();

    let boosted = brightness.saturating_add(40);
    let dimmed = brightness.saturating_sub(250);
    let next_id = packet_id.wrapping_add(3);

    println!("После усиления: {boosted}");
    println!("После снижения: {dimmed}");
    println!("Следующий ID пакета: {next_id}");
}
