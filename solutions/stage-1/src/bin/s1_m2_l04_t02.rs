use std::io::{self, Read};

fn clamp_in_place(value: &mut i32, min: i32, max: i32) {
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut nums = input.split_whitespace().map(|s| s.parse::<i32>().unwrap());

    let mut value = nums.next().unwrap();
    let min = nums.next().unwrap();
    let max = nums.next().unwrap();

    clamp_in_place(&mut value, min, max);
    println!("{value}");
}
