use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_block_expr_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t01"));
    assert_eq!(stdout, "Блок расчёта завершён\nБайт: 576\nПакетов: 9\n");
}

#[test]
fn task_02_discount_block_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t02"));
    assert_eq!(stdout, "Товаров: 3\nИтого к оплате: 2485.00\n");
}

#[test]
fn task_03_nested_shadowing_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t03"));
    assert_eq!(
        stdout,
        concat!(
            "До теста: лимит=100, режим=P\n",
            "Во время теста: лимит=300, режим=T\n",
            "После теста: лимит=100, режим=P\n"
        )
    );
}

#[test]
fn task_04_scope_mutation_vs_shadowing_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t04"));
    assert_eq!(
        stdout,
        concat!(
            "После раунда 1: 75\n",
            "Прогноз с удвоением: 150\n",
            "Итоговый счёт: 75\n",
            "Расчётный бонус: 140\n"
        )
    );
}

#[test]
fn task_05_telemetry_pipeline_blocks_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t05"));
    assert_eq!(
        stdout,
        concat!(
            "Напряжение: 3.30 В\n",
            "В норме: true\n",
            "Запас до порога: 300 мВ\n"
        )
    );
}
