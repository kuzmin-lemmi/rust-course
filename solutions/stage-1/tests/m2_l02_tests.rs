use stage1_solutions::run_bin_with_stdin;

#[test]
fn m2_l02_t01_sensor_stats() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l02_t01");
    assert_eq!(
        run_bin_with_stdin(bin, "12\n25\n18\n30\n9\n21\n20\n"),
        "Сумма: 115\nМинимум: 9, максимум: 30\nВыше порога: 3\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "-5\n-2\n-10\n-1\n-4\n-3\n0\n"),
        "Сумма: -25\nМинимум: -10, максимум: -1\nВыше порога: 0\n"
    );
}

#[test]
fn m2_l02_t02_shift_left() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l02_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "10\n20\n30\n40\n50\n"),
        "До: [10, 20, 30, 40, 50]\nПосле: [20, 30, 40, 50, 10]\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "1\n2\n3\n4\n5\n"),
        "До: [1, 2, 3, 4, 5]\nПосле: [2, 3, 4, 5, 1]\n"
    );
}

#[test]
fn m2_l02_t03_packet_codes() {
    let bin = env!("CARGO_BIN_EXE_s1_m2_l02_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "200\n201\n404\n503\n200\n500\n429\n200\n"),
        "2xx: 4, 4xx: 2, 5xx: 2\nИндекс первого 5xx: 3\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "200\n204\n400\n401\n200\n201\n404\n200\n"),
        "2xx: 5, 4xx: 3, 5xx: 0\nИндекс первого 5xx: -1\n"
    );
}
