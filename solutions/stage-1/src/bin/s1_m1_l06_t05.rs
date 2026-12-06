use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let nodes: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let traffic_gb: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let annual_plan: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let region: char = input.trim().parse().unwrap();

    let plan_name = if nodes >= 10 || traffic_gb >= 5_000 {
        "Enterprise"
    } else if nodes >= 4 || traffic_gb >= 1_000 {
        "Team"
    } else {
        "Starter"
    };

    let base_monthly: f64 = if nodes >= 10 || traffic_gb >= 5_000 {
        12_000.0
    } else if nodes >= 4 || traffic_gb >= 1_000 {
        4_500.0
    } else {
        1_200.0
    };

    let region_surcharge: f64 = if region == 'E' { 300.0 } else { 0.0 };

    let final_monthly = {
        let subtotal = base_monthly + region_surcharge;
        if annual_plan {
            subtotal * 0.85
        } else {
            subtotal
        }
    };

    println!("Тариф: {plan_name} [регион {region}]");
    println!(
        "База с регионом: {:.2} руб./мес",
        base_monthly + region_surcharge
    );
    println!("К оплате: {final_monthly:.2} руб./мес");
}
