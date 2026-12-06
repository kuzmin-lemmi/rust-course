use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let is_authenticated: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_admin: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_banned: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let trust_score: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let failed_logins: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let active_nodes: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let pending_requests: u32 = input.trim().parse().unwrap();

    let can_read = is_authenticated && !is_banned;
    let can_edit = can_read && (is_admin || trust_score >= 80);
    let needs_review = !is_admin && (failed_logins >= 3 || trust_score < 50);
    let load_ok = active_nodes > 0 && pending_requests / active_nodes <= 100;

    println!("Чтение: {can_read}");
    println!("Редактирование: {can_edit}");
    println!("Нужна проверка: {needs_review}");
    println!("Нагрузка в норме: {load_ok}");
}
