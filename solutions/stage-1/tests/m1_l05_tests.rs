use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_block_expr_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l05_t01"));
    assert_eq!(stdout, "Блок расчёта завершён\nБайт: 576\nПакетов: 9\n");
}

#[test]
fn task_02_discount_block_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l05_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "850.0\n3\n10.0\n190.0\n"),
        "Товаров: 3\nИтого к оплате: 2485.00\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "1000.0\n2\n0.0\n0.0\n"),
        "Товаров: 2\nИтого к оплате: 2000.00\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "500.0\n4\n25.0\n150.0\n"),
        "Товаров: 4\nИтого к оплате: 1650.00\n"
    );
}

#[test]
fn task_03_nested_shadowing_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l05_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "100\nP\n"),
        concat!(
            "До теста: лимит=100, режим=P\n",
            "Во время теста: лимит=300, режим=T\n",
            "После теста: лимит=100, режим=P\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "40\nS\n"),
        concat!(
            "До теста: лимит=40, режим=S\n",
            "Во время теста: лимит=120, режим=T\n",
            "После теста: лимит=40, режим=S\n"
        )
    );
}

#[test]
fn task_04_scope_mutation_vs_shadowing_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l05_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "50\n25\n"),
        concat!(
            "После раунда 1: 75\n",
            "Прогноз с удвоением: 150\n",
            "Итоговый счёт: 75\n",
            "Расчётный бонус: 140\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "10\n5\n"),
        concat!(
            "После раунда 1: 15\n",
            "Прогноз с удвоением: 30\n",
            "Итоговый счёт: 15\n",
            "Расчётный бонус: 20\n"
        )
    );
}

#[test]
fn task_05_telemetry_pipeline_blocks_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l05_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "3340\n-40\n3.60\n"),
        concat!(
            "Напряжение: 3.30 В\n",
            "В норме: true\n",
            "Запас до порога: 300 мВ\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3700\n50\n3.60\n"),
        concat!(
            "Напряжение: 3.75 В\n",
            "В норме: false\n",
            "Запас до порога: -150 мВ\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "2950\n-50\n3.60\n"),
        concat!(
            "Напряжение: 2.90 В\n",
            "В норме: false\n",
            "Запас до порога: 700 мВ\n"
        )
    );
}
