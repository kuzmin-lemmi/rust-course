use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_server_load_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t01"));
    assert_eq!(
        stdout,
        "Единиц нагрузки: 20\nВзвешенная нагрузка: 30.00\n"
    );
}

#[test]
fn task_02_bytes_converter_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t02"));
    assert_eq!(
        stdout,
        "Байт: 2621440\nКилобайт: 2560\nПолных МБ: 2\nТочно МБ: 2.50\n"
    );
}

#[test]
fn task_03_uptime_split_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t03"));
    assert_eq!(
        stdout,
        "Всего секунд: 9385\nАптайм: 2 ч 36 мин 25 сек\n"
    );
}

#[test]
fn task_04_safe_brightness_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t04"));
    assert_eq!(
        stdout,
        "После усиления: 255\nПосле снижения: 0\nСледующий ID пакета: 1\n"
    );
}

#[test]
fn task_05_latency_report_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t05"));
    assert_eq!(
        stdout,
        concat!(
            "Сумма: 74 мс\n",
            "Среднее (целое): 24 мс\n",
            "Среднее (точно): 24.67 мс\n",
            "Запас до лимита: 5.33 мс\n"
        )
    );
}
