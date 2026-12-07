use std::io;

fn is_packet_valid(code: u16, temp_c: i32) -> bool {
    (200..500).contains(&code) && (-40..=125).contains(&temp_c)
}

fn calc_health_grade(ok_count: u32, total: u32, max_temp: i32) -> char {
    if total == 0 || ok_count == 0 {
        return 'N';
    }
    if max_temp >= 90 || ok_count * 100 / total < 70 {
        return 'C';
    }
    if max_temp >= 75 || ok_count < total {
        return 'W';
    }
    'O'
}

fn print_telemetry_report(node_id: u16, total: u32, ok_count: u32, sum_temp: i32, max_temp: i32) {
    let grade = calc_health_grade(ok_count, total, max_temp);
    let avg_temp = if ok_count == 0 {
        0.0
    } else {
        sum_temp as f64 / ok_count as f64
    };
    let shown_max = if ok_count == 0 { 0 } else { max_temp };

    println!("Узел: #{node_id:04} | Статус: [{grade}]");
    println!("Пакетов: {ok_count}/{total} (валидных)");
    println!("Температура: средн. {avg_temp:.1} C, макс. {shown_max} C");
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let node_id: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let n: u32 = input.trim().parse().unwrap();

    let mut ok_count: u32 = 0;
    let mut sum_temp: i32 = 0;
    let mut max_temp: i32 = -40;

    for _ in 0..n {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let code: u16 = input.trim().parse().unwrap();

        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let temp_c: i32 = input.trim().parse().unwrap();

        if is_packet_valid(code, temp_c) {
            if ok_count == 0 || temp_c > max_temp {
                max_temp = temp_c;
            }
            ok_count += 1;
            sum_temp += temp_c;
        }
    }

    print_telemetry_report(node_id, n, ok_count, sum_temp, max_temp);
}
