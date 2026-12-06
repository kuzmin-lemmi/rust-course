use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut score: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let round_gain: i32 = input.trim().parse().unwrap();

    {
        score += round_gain;
        println!("После раунда 1: {score}");
    }

    let preview_bonus = {
        let score = score * 2;
        println!("Прогноз с удвоением: {score}");
        score - 10
    };

    println!("Итоговый счёт: {score}");
    println!("Расчётный бонус: {preview_bonus}");
}
