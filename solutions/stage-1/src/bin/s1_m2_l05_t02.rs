use std::io::{self, Read};

fn scale_slice(slice: &mut [i32], factor: i32) {
    for item in slice.iter_mut() {
        *item *= factor;
    }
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
    let factor: i32 = tokens.next().unwrap().parse().unwrap();

    scale_slice(&mut arr[start..end], factor);

    println!(
        "{} {} {} {} {} {}",
        arr[0], arr[1], arr[2], arr[3], arr[4], arr[5]
    );
}
