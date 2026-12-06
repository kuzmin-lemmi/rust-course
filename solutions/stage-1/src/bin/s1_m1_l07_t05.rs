use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let limit: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let target_product: u32 = input.trim().parse().unwrap();

    let mut found_row: u32 = 0;
    let mut found_col: u32 = 0;
    let mut checks: u32 = 0;

    'search: for row in 1..=limit {
        for col in 1..=limit {
            checks += 1;
            if row != col && row * col == target_product {
                found_row = row;
                found_col = col;
                break 'search;
            }
        }
    }

    println!("Найдена пара: {found_row} x {found_col}");
    println!("Выполнено проверок: {checks}");
}
