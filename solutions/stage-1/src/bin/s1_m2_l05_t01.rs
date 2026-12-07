use std::io::{self, Read};

fn sum_slice(slice: &[i32]) -> i32 {
    let mut sum = 0;
    for &x in slice {
        sum += x;
    }
    sum
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();

    let mut arr = [0_i32; 6];
    for item in &mut arr {
        *item = tokens.next().unwrap().parse().unwrap();
    }
    let start: usize = tokens.next().unwrap().parse().unwrap();
    let end: usize = tokens.next().unwrap().parse().unwrap();

    let total = sum_slice(&arr);
    let part = sum_slice(&arr[start..end]);

    println!("{total} {part}");
}
