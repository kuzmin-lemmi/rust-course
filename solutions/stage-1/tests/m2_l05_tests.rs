use stage1_solutions::run_bin_with_stdin;

#[test]
fn l05_t01_sum_slice() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t01", "10 20 30 40 50 60\n1 4\n"),
        "210 90\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t01", "1 2 3 4 5 6\n0 6\n"),
        "21 21\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t01", "5 -2 8 -1 4 0\n3 3\n"),
        "14 0\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t01", "-5 -4 -3 -2 -1 10\n0 5\n"),
        "-5 -15\n"
    );
}

#[test]
fn l05_t02_scale_slice() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t02", "1 2 3 4 5 6\n1 4 10\n"),
        "1 20 30 40 5 6\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t02", "2 -3 4 0 5 -1\n0 6 -2\n"),
        "-4 6 -8 0 -10 2\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t02", "7 8 9 10 11 12\n2 2 5\n"),
        "7 8 9 10 11 12\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t02", "1 1 1 1 1 1\n4 6 0\n"),
        "1 1 1 1 0 0\n"
    );
}

#[test]
fn l05_t03_sliding_window_max() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t03", "3 1 5 2 8 4\n3\n"),
        "5 5 8 8\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t03", "-5 -2 -9 -1 -4 -3\n2\n"),
        "-2 -2 -1 -1 -3\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t03", "4 7 2 9 1 6\n6\n"),
        "9\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l05_t03", "10 20 30 40 50 60\n1\n"),
        "10 20 30 40 50 60\n"
    );
}
