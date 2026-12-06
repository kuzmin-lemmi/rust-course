fn main() {
    let item_price: f64 = 850.0;
    let quantity: u32 = 3;
    let discount_pct: f64 = 10.0;
    let delivery_fee: f64 = 190.0;

    let final_total: f64 = {
        let subtotal = item_price * quantity as f64;
        let discount = subtotal * (discount_pct / 100.0);
        subtotal - discount + delivery_fee
    };

    println!("Товаров: {quantity}");
    println!("Итого к оплате: {final_total:.2}");
}
