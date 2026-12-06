use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_counter_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l02_t01"));
    assert_eq!(stdout, "Попыток: 3 из 5\n");
}

#[test]
fn task_02_sensor_shadowing_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l02_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "20\n"),
        "Исходное: 20\nПосле калибровки: 60\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "0\n"),
        "Исходное: 0\nПосле калибровки: 0\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "-4\n"),
        "Исходное: -4\nПосле калибровки: -12\n"
    );
}

#[test]
fn task_03_swap_ports_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l02_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "8080\n9090\n"),
        "До: primary=8080, backup=9090\nПосле: primary=9090, backup=8080\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "443\n8443\n"),
        "До: primary=443, backup=8443\nПосле: primary=8443, backup=443\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3000\n3000\n"),
        "До: primary=3000, backup=3000\nПосле: primary=3000, backup=3000\n"
    );
}

#[test]
fn task_04_type_shadowing_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l02_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "rust_dev\n"),
        "Итоговая длина: 12\n"
    );
    assert_eq!(run_bin_with_stdin(bin, "api\n"), "Итоговая длина: 7\n");
    assert_eq!(run_bin_with_stdin(bin, "a\n"), "Итоговая длина: 5\n");
}

#[test]
fn task_05_balance_ledger_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l02_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "1000\n350\n420\n30\n"),
        "Старт: 1000\nПосле пополнения: 1350\nПосле заказа: 930\nИтог: 900 (комиссия: 30)\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "500\n100\n200\n15\n"),
        "Старт: 500\nПосле пополнения: 600\nПосле заказа: 400\nИтог: 385 (комиссия: 15)\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "200\n0\n150\n50\n"),
        "Старт: 200\nПосле пополнения: 200\nПосле заказа: 50\nИтог: 0 (комиссия: 50)\n"
    );
}
