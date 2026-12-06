fn main() {
    let mut score: i32 = 50;

    {
        score += 25;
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
