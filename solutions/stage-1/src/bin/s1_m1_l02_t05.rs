fn main() {
    let mut balance = 1000;
    let service_fee = 30;

    println!("Старт: {balance}");

    balance += 350;
    println!("После пополнения: {balance}");

    balance -= 420;
    println!("После заказа: {balance}");

    balance -= service_fee;
    println!("Итог: {balance} (комиссия: {service_fee})");
}
