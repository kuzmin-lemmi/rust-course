use stage1_solutions::run_bin_with_stdin;

#[test]
fn m2_l01_t01_normalize_pair() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l01_t01");
    assert_eq!(
        run_bin_with_stdin(bin, "42\n15\n"),
        "Минимум: 15\nМаксимум: 42\nРазброс: 27\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "-5\n10\n"),
        "Минимум: -5\nМаксимум: 10\nРазброс: 15\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "7\n7\n"),
        "Минимум: 7\nМаксимум: 7\nРазброс: 0\n"
    );
}

#[test]
fn m2_l01_t02_check_temp() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l01_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "72\n5\n80\n"),
        "Температура: 77 C\nВ норме: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "85\n3\n80\n"),
        "Температура: 88 C\nВ норме: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "82\n-2\n80\n"),
        "Температура: 80 C\nВ норме: true\n"
    );
}

#[test]
fn m2_l01_t03_point_delta() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l01_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "2.5\n4.0\n6.0\n1.5\n"),
        "Смещение: (3.5, -2.5)\nМанхэттенское расстояние: 6.0\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "-1.0\n-2.0\n3.0\n2.0\n"),
        "Смещение: (4.0, 4.0)\nМанхэттенское расстояние: 8.0\n"
    );
}
