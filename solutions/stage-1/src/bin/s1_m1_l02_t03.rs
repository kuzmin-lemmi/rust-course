// Ручной обмен нужен методически: ссылки (&mut) и std::mem::swap ещё не изучены.
#[allow(clippy::manual_swap)]
fn main() {
    let mut primary_port = 8080;
    let mut backup_port = 9090;

    println!("До: primary={primary_port}, backup={backup_port}");

    let temp = primary_port;
    primary_port = backup_port;
    backup_port = temp;

    println!("После: primary={primary_port}, backup={backup_port}");
}
