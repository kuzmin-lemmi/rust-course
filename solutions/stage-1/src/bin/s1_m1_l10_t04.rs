use std::io;

fn expected_check_digit(body: u32) -> u32 {
    let mut temp = body;
    let mut sum: u32 = 0;
    while temp > 0 {
        sum += temp % 10;
        temp /= 10;
    }
    sum % 10
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let device_code: u32 = input.trim().parse().unwrap();

    let body = device_code / 10;
    let check_digit = device_code % 10;
    let expected = expected_check_digit(body);

    println!("Код: {device_code:06}");
    println!("Ожидаемая контрольная: {expected}");
    println!("Валиден: {}", check_digit == expected);
}
