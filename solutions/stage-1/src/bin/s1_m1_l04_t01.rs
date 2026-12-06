fn main() {
    let role_badge: char = 'A';
    let is_active: bool = true;
    let retries_left: u32 = 2;

    let can_deploy = is_active && retries_left > 0;

    println!("Роль: {role_badge}");
    println!("Активен: {is_active}");
    println!("Можно деплоить: {can_deploy}");
}
