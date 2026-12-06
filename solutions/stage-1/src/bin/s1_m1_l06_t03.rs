fn main() {
    let order_total: f64 = 3_400.0;
    let weight_kg: f64 = 6.2;
    let is_express = true;

    let base_delivery = if order_total >= 5_000.0 {
        0.0
    } else if weight_kg > 10.0 {
        600.0
    } else if weight_kg > 5.0 {
        400.0
    } else {
        250.0
    };

    let express_fee = if is_express { 350.0 } else { 0.0 };
    let delivery_total = base_delivery + express_fee;
    let grand_total = order_total + delivery_total;

    println!("Заказ: {order_total:.2} руб.");
    println!("Доставка: {delivery_total:.2} руб.");
    println!("Итого: {grand_total:.2} руб.");
}
