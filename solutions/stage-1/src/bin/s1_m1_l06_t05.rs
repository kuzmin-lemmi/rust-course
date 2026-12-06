fn main() {
    let nodes: u32 = 6;
    let traffic_gb: u32 = 1_500;
    let annual_plan = true;
    let region: char = 'E';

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
