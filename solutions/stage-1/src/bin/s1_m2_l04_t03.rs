use std::io::{self, Read};

fn zero_negatives(data: &mut [i32; 4]) -> usize {
    let mut replaced = 0_usize;
    for item in data.iter_mut() {
        if *item < 0 {
            *item = 0;
            replaced += 1;
        }
    }
    replaced
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut nums = input.split_whitespace().map(|s| s.parse::<i32>().unwrap());

    let mut data = [0_i32; 4];
    for item in &mut data {
        *item = nums.next().unwrap();
    }

    let replaced = zero_negatives(&mut data);
    println!("{} {} {} {}", data[0], data[1], data[2], data[3]);
    println!("{replaced}");
}
