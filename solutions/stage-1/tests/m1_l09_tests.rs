use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_cascade_fix_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l09_t01"));
    assert_eq!(stdout, "Удвоенная ставка: 200\nИтого со скидкой: 250\n");
}

#[test]
fn task_02_clippy_cleanup_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l09_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "85\n1\n"),
        "Высокая нагрузка: true\nПауза: 250 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "40\n3\n"),
        "Высокая нагрузка: true\nПауза: 750 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "50\n2\n"),
        "Высокая нагрузка: false\nПауза: 500 мс\n"
    );
}

#[test]
fn task_03_port_validator_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l09_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "443\n"),
        "Порт 443: валиден=true, класс=S\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "8080\n"),
        "Порт 8080: валиден=true, класс=U\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "50000\n"),
        "Порт 50000: валиден=true, класс=D\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "0\n"),
        "Порт 0: валиден=false, класс=I\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "70000\n"),
        "Порт 70000: валиден=false, класс=I\n"
    );
}

#[test]
fn task_04_retry_counter_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l09_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "100\n500\n"),
        "Итоговая задержка: 800 мс\nШагов: 3\nДостигнут предел: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "500\n500\n"),
        "Итоговая задержка: 500 мс\nШагов: 0\nДостигнут предел: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "50\n150\n"),
        "Итоговая задержка: 200 мс\nШагов: 2\nДостигнут предел: true\n"
    );
}
