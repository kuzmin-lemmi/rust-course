fn main() {
    let brightness: u8 = 240;
    let packet_id: u8 = 254;

    let boosted = brightness.saturating_add(40);
    let dimmed = brightness.saturating_sub(250);
    let next_id = packet_id.wrapping_add(3);

    println!("После усиления: {boosted}");
    println!("После снижения: {dimmed}");
    println!("Следующий ID пакета: {next_id}");
}
