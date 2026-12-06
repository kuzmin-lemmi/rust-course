use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut balance: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let deposit: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let order_cost: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let service_fee: i32 = input.trim().parse().unwrap();

    println!("Старт: {balance}");

    balance += deposit;
    println!("После пополнения: {balance}");

    balance -= order_cost;
    println!("После заказа: {balance}");

    balance -= service_fee;
    println!("Итог: {balance} (комиссия: {service_fee})");
}
