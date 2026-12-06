fn main() {
    let cpu_cores: u32 = 8;
    let base_load: i32 = 12;
    let scale: f64 = 1.5;

    let total_units: u32 = cpu_cores + base_load as u32;
    let weighted_load: f64 = total_units as f64 * scale;

    println!("Единиц нагрузки: {total_units}");
    println!("Взвешенная нагрузка: {weighted_load:.2}");
}
