use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut nums = input.split_whitespace().map(|s| s.parse::<i32>().unwrap());

    let mut grid = [[0_i32; 3]; 2];
    for row in &mut grid {
        for cell in row {
            *cell = nums.next().unwrap();
        }
    }

    let mut row_sums = [0_i32; 2];
    let mut col_sums = [0_i32; 3];

    for (r, row) in grid.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            row_sums[r] += val;
            col_sums[c] += val;
        }
    }

    println!("{} {}", row_sums[0], row_sums[1]);
    println!("{} {} {}", col_sums[0], col_sums[1], col_sums[2]);
}
