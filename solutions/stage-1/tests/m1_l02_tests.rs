use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_counter_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t01"));
    assert_eq!(stdout, "Попыток: 3 из 5\n");
}

#[test]
fn task_02_sensor_shadowing_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t02"));
    assert_eq!(stdout, "Исходное: 20\nПосле калибровки: 60\n");
}

#[test]
fn task_03_swap_ports_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t03"));
    assert_eq!(
        stdout,
        "До: primary=8080, backup=9090\nПосле: primary=9090, backup=8080\n"
    );
}

#[test]
fn task_04_type_shadowing_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t04"));
    assert_eq!(stdout, "Итоговая длина: 12\n");
}

#[test]
fn task_05_balance_ledger_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t05"));
    assert_eq!(
        stdout,
        "Старт: 1000\nПосле пополнения: 1350\nПосле заказа: 930\nИтог: 900 (комиссия: 30)\n"
    );
}
