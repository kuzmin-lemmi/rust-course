use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_signatures_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t01"));
    assert_eq!(stdout, "Квадрат: 36\nСумма: 22\nС бонусом: 125\n");
}

#[test]
fn task_02_early_return_validator_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t02"));
    assert_eq!(
        stdout,
        concat!(
            "Тест 1: 100.00 Мбит/с\n",
            "Тест 2: 50.00 Мбит/с\n",
            "Тест 3: 0.00 Мбит/с\n",
            "Тест 4: 0.00 Мбит/с\n"
        )
    );
}

#[test]
fn task_03_order_decomposition_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t03"));
    assert_eq!(
        stdout,
        "Заказ 1: 3060.00\nЗаказ 2: 5400.00\nЗаказ 3: 1600.00\n"
    );
}

#[test]
fn task_04_retry_backoff_fn_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t04"));
    assert_eq!(
        stdout,
        "0 попыток: 0 мс\n3 попытки: 700 мс\n5 попыток: 2100 мс\n"
    );
}

#[test]
fn task_05_server_health_report_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t05"));
    assert_eq!(
        stdout,
        concat!(
            "#0001 | [O] | healthy=true  | cpu= 42% | temp=58 C\n",
            "#0002 | [W] | healthy=false | cpu= 88% | temp=72 C\n",
            "#0003 | [C] | healthy=false | cpu= 95% | temp=93 C\n"
        )
    );
}
