use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();

    let mut map = [[0_u8; 4]; 4];
    for row in &mut map {
        for cell in row {
            *cell = tokens.next().unwrap().parse::<u8>().unwrap();
        }
    }

    let r: usize = tokens.next().unwrap().parse().unwrap();
    let c: usize = tokens.next().unwrap().parse().unwrap();

    let mut total_active = 0_usize;
    for row in map {
        for cell in row {
            if cell == 1 {
                total_active += 1;
            }
        }
    }

    let mut neighbors = 0_usize;
    if r > 0 && map[r - 1][c] == 1 {
        neighbors += 1;
    }
    if r + 1 < 4 && map[r + 1][c] == 1 {
        neighbors += 1;
    }
    if c > 0 && map[r][c - 1] == 1 {
        neighbors += 1;
    }
    if c + 1 < 4 && map[r][c + 1] == 1 {
        neighbors += 1;
    }

    println!("{total_active} {neighbors}");
}
