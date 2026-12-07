use std::io::{self, Read};

fn max_in_slice(slice: &[i32]) -> i32 {
    let mut best = slice[0];
    for &x in &slice[1..] {
        if x > best {
            best = x;
        }
    }
    best
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();

    let mut arr = [0_i32; 6];
    for item in &mut arr {
        *item = tokens.next().unwrap().parse().unwrap();
    }
    let k: usize = tokens.next().unwrap().parse().unwrap();

    for i in 0..=(arr.len() - k) {
        if i > 0 {
            print!(" ");
        }
        print!("{}", max_in_slice(&arr[i..i + k]));
    }
    println!();
}
