use std::io;

/// Считает базовую стоимость товаров без скидки.
fn calc_subtotal(price: f64, qty: u32) -> f64 {
    price * qty as f64
}

/// Возвращает процент скидки по сумме заказа и статусу VIP.
fn calc_discount_pct(subtotal: f64, is_vip: bool) -> f64 {
    if is_vip && subtotal >= 3_000.0 {
        return 15.0;
    }
    if is_vip || subtotal >= 5_000.0 {
        return 10.0;
    }
    0.0
}

/// Возвращает итоговую цену заказа после применения скидки.
fn calc_final_price(price: f64, qty: u32, is_vip: bool) -> f64 {
    let subtotal = calc_subtotal(price, qty);
    let discount_pct = calc_discount_pct(subtotal, is_vip);
    subtotal * (1.0 - discount_pct / 100.0)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let price: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let qty: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_vip: bool = input.trim().parse().unwrap();

    println!("Итого: {:.2}", calc_final_price(price, qty, is_vip));
}
