use stage1_solutions::run_bin_with_stdin;

#[test]
fn l04_t01_fix_references() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t01", "10 20 5\n"),
        "30 15 35\n"
    );
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t01", "-4 7 4\n"), "3 0 7\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t01", "0 0 -3\n"), "0 -3 -3\n");
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t01", "100 -50 25\n"),
        "50 125 75\n"
    );
}

#[test]
fn l04_t02_clamp_in_place() {
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t02", "150 0 100\n"), "100\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t02", "-20 0 100\n"), "0\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t02", "42 0 100\n"), "42\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t02", "-5 -10 -1\n"), "-5\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l04_t02", "-15 -10 -1\n"), "-10\n");
}

#[test]
fn l04_t03_zero_negatives() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t03", "-3 5 -1 0\n"),
        "0 5 0 0\n2\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t03", "1 2 3 4\n"),
        "1 2 3 4\n0\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t03", "-1 -2 -3 -4\n"),
        "0 0 0 0\n4\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l04_t03", "0 -100 0 7\n"),
        "0 0 0 7\n1\n"
    );
}
