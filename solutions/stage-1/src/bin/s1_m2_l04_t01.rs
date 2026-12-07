use std::io::{self, Read};

fn sum_pair(x: &i32, y: &i32) -> i32 {
    *x + *y
}

fn add_in_place(target: &mut i32, delta: i32) {
    *target += delta;
}

fn add_from(src: &i32, dst: &mut i32) {
    *dst += *src;
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut nums = input.split_whitespace().map(|s| s.parse::<i32>().unwrap());

    let mut a = nums.next().unwrap();
    let mut b = nums.next().unwrap();
    let delta = nums.next().unwrap();

    let initial_sum = sum_pair(&a, &b);
    add_in_place(&mut a, delta);
    add_from(&a, &mut b);

    println!("{initial_sum} {a} {b}");
}
