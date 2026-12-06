use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let order_total: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let weight_kg: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_express: bool = input.trim().parse().unwrap();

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
