fn main() {
    let mut found_row: u32 = 0;
    let mut found_col: u32 = 0;
    let mut checks: u32 = 0;

    'search: for row in 1..=5 {
        for col in 1..=5 {
            checks += 1;
            if row != col && row * col == 12 {
                found_row = row;
                found_col = col;
                break 'search;
            }
        }
    }

    println!("Найдена пара: {found_row} x {found_col}");
    println!("Выполнено проверок: {checks}");
}
