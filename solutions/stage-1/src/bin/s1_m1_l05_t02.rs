use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let item_price: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let quantity: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let discount_pct: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let delivery_fee: f64 = input.trim().parse().unwrap();

    let final_total: f64 = {
        let subtotal = item_price * quantity as f64;
        let discount = subtotal * (discount_pct / 100.0);
        subtotal - discount + delivery_fee
    };

    println!("Товаров: {quantity}");
    println!("Итого к оплате: {final_total:.2}");
}
