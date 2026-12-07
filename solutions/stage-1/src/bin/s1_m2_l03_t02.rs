use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut nums = input.split_whitespace().map(|s| s.parse::<i32>().unwrap());

    let mut matrix = [[0_i32; 3]; 3];
    for row in &mut matrix {
        for cell in row {
            *cell = nums.next().unwrap();
        }
    }

    let mut transposed = [[0_i32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            transposed[c][r] = matrix[r][c];
        }
    }

    for row in transposed {
        println!("{} {} {}", row[0], row[1], row[2]);
    }
}
