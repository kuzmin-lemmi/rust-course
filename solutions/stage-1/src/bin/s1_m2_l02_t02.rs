use std::io;

fn shift_left(arr: [i32; 5]) -> [i32; 5] {
    [arr[1], arr[2], arr[3], arr[4], arr[0]]
}

fn main() {
    let mut buf = [0_i32; 5];
    let mut input = String::new();

    for item in &mut buf {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        *item = input.trim().parse().unwrap();
    }

    let shifted = shift_left(buf);
    println!("До: {buf:?}");
    println!("После: {shifted:?}");
}
