fn calc_total(price: u32, qty: u32, discount: u32) -> u32 {
    price * qty - discount
}

fn main() {
    let base_rate: u32 = 100;
    let doubled = base_rate * 2;
    let total = calc_total(base_rate, 3, 50);

    println!("Удвоенная ставка: {doubled}");
    println!("Итого со скидкой: {total}");
}
