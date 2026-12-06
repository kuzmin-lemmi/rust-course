fn main() {
    let retries: u32 = 2;
    let is_vip = false;

    let mode = if retries > 0 { "retry" } else { "stop" };
    let bonus = if is_vip { 500 } else { 0 };
    let discount_pct: u32 = if is_vip { 15 } else { 0 };

    println!("Режим: {mode}");
    println!("Бонус: {bonus}");
    println!("Скидка: {discount_pct}%");
}
