use stage1_solutions::run_bin_with_stdin;

#[test]
fn l06_t01_utf8_stats() {
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t01", "Rust\n"), "4 4\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t01", "Привет\n"), "12 6\n");
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t01", "  Rust 2026!  \n"),
        "10 10\n"
    );
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t01", "Ёж 1\n"), "6 4\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t01", "   \n"), "0 0\n");
}

#[test]
fn l06_t02_command_prefix() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t02", "  GET user:42 \n"),
        "READ\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t02", "SET temp 25\n"),
        "WRITE\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t02", "\tDEL cache\n"),
        "DELETE\n"
    );
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t02", "   \n"), "EMPTY\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t02", "GETALL\n"), "UNKNOWN\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t02", "PING\n"), "UNKNOWN\n");
}

#[test]
fn l06_t03_tag_validator() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t03", "#rust_2026\n"),
        "VALID\n"
    );
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "#go\n"), "VALID\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "#a\n"), "INVALID\n");
    assert_eq!(
        run_bin_with_stdin("s1_m2_l06_t03", "#very_long_tag\n"),
        "INVALID\n"
    );
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "rust\n"), "INVALID\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "#Rust\n"), "INVALID\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "#раст\n"), "INVALID\n");
    assert_eq!(run_bin_with_stdin("s1_m2_l06_t03", "#a-b\n"), "INVALID\n");
}
