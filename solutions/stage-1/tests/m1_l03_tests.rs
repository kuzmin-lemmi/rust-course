use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_server_load_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l03_t01"));
    assert_eq!(stdout, "Единиц нагрузки: 20\nВзвешенная нагрузка: 30.00\n");
}

#[test]
fn task_02_bytes_converter_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l03_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "2621440\n"),
        "Байт: 2621440\nКилобайт: 2560\nПолных МБ: 2\nТочно МБ: 2.50\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "1048576\n"),
        "Байт: 1048576\nКилобайт: 1024\nПолных МБ: 1\nТочно МБ: 1.00\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "512000\n"),
        "Байт: 512000\nКилобайт: 500\nПолных МБ: 0\nТочно МБ: 0.49\n"
    );
}

#[test]
fn task_03_uptime_split_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l03_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "9385\n"),
        "Всего секунд: 9385\nАптайм: 2 ч 36 мин 25 сек\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3661\n"),
        "Всего секунд: 3661\nАптайм: 1 ч 1 мин 1 сек\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "59\n"),
        "Всего секунд: 59\nАптайм: 0 ч 0 мин 59 сек\n"
    );
}

#[test]
fn task_04_safe_brightness_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l03_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "240\n254\n"),
        "После усиления: 255\nПосле снижения: 0\nСледующий ID пакета: 1\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "100\n10\n"),
        "После усиления: 140\nПосле снижения: 0\nСледующий ID пакета: 13\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "255\n255\n"),
        "После усиления: 255\nПосле снижения: 5\nСледующий ID пакета: 2\n"
    );
}

#[test]
fn task_05_latency_report_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l03_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "18\n25\n31\n30.0\n"),
        concat!(
            "Сумма: 74 мс\n",
            "Среднее (целое): 24 мс\n",
            "Среднее (точно): 24.67 мс\n",
            "Запас до лимита: 5.33 мс\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "10\n20\n30\n25.0\n"),
        concat!(
            "Сумма: 60 мс\n",
            "Среднее (целое): 20 мс\n",
            "Среднее (точно): 20.00 мс\n",
            "Запас до лимита: 5.00 мс\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "50\n40\n60\n45.0\n"),
        concat!(
            "Сумма: 150 мс\n",
            "Среднее (целое): 50 мс\n",
            "Среднее (точно): 50.00 мс\n",
            "Запас до лимита: -5.00 мс\n"
        )
    );
}
