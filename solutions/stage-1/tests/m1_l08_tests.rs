use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_signatures_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l08_t01"));
    assert_eq!(stdout, "Квадрат: 36\nСумма: 22\nС бонусом: 125\n");
}

#[test]
fn task_02_early_return_validator_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l08_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "100.0\n8.0\n"),
        "Скорость: 100.00 Мбит/с\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "25.0\n4.0\n"),
        "Скорость: 50.00 Мбит/с\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "100.0\n0.0\n"),
        "Скорость: 0.00 Мбит/с\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "-10.0\n5.0\n"),
        "Скорость: 0.00 Мбит/с\n"
    );
}

#[test]
fn task_03_order_decomposition_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l08_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "1200.0\n3\ntrue\n"),
        "Итого: 3060.00\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "1500.0\n4\nfalse\n"),
        "Итого: 5400.00\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "800.0\n2\nfalse\n"),
        "Итого: 1600.00\n"
    );
}

#[test]
fn task_04_retry_backoff_fn_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l08_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "0\n100\n1000\n"),
        "Суммарная пауза: 0 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n100\n1000\n"),
        "Суммарная пауза: 700 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "5\n200\n500\n"),
        "Суммарная пауза: 2100 мс\n"
    );
}

#[test]
fn task_05_server_health_report_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l08_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "1\n42\n58\n0\n"),
        "#0001 | [O] | healthy=true  | cpu= 42% | temp=58 C\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "2\n88\n72\n1\n"),
        "#0002 | [W] | healthy=false | cpu= 88% | temp=72 C\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n95\n93\n7\n"),
        "#0003 | [C] | healthy=false | cpu= 95% | temp=93 C\n"
    );
}
