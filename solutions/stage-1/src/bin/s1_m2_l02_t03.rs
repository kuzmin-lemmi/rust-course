use std::io;

fn main() {
    let mut codes = [0_u16; 8];
    let mut input = String::new();

    for item in &mut codes {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        *item = input.trim().parse().unwrap();
    }

    let mut ok_2xx: u32 = 0;
    let mut err_4xx: u32 = 0;
    let mut err_5xx: u32 = 0;
    let mut first_5xx: i32 = -1;

    for (idx, code) in codes.iter().enumerate() {
        let cls = code / 100;
        if cls == 2 {
            ok_2xx += 1;
        } else if cls == 4 {
            err_4xx += 1;
        } else if cls == 5 {
            err_5xx += 1;
            if first_5xx == -1 {
                first_5xx = idx as i32;
            }
        }
    }

    println!("2xx: {ok_2xx}, 4xx: {err_4xx}, 5xx: {err_5xx}");
    println!("Индекс первого 5xx: {first_5xx}");
}
