use stage1_solutions::run_bin_with_stdin;

#[test]
fn l03_t01_row_and_col_sums() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t01", "1 2 3\n4 5 6\n"),
        "6 15\n5 7 9\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t01", "-1 0 5\n2 -3 4\n"),
        "4 3\n1 -3 9\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t01", "0 0 0 0 0 0\n"),
        "0 0\n0 0 0\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t01", "10 20 30 40 50 60\n"),
        "60 150\n50 70 90\n"
    );
}

#[test]
fn l03_t02_transpose_3x3() {
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t02", "1 2 3\n4 5 6\n7 8 9\n"),
        "1 4 7\n2 5 8\n3 6 9\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t02", "5 0 -1\n0 5 2\n-1 2 5\n"),
        "5 0 -1\n0 5 2\n-1 2 5\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t02", "1 0 0\n0 0 0\n0 0 9\n"),
        "1 0 0\n0 0 0\n0 0 9\n"
    );
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t02", "-2 4 7\n1 0 3\n8 -5 6\n"),
        "-2 1 8\n4 0 -5\n7 3 6\n"
    );
}

#[test]
fn l03_t03_active_cells_and_neighbors() {
    let map1 = "\
1 0 1 0
0 1 1 0
1 1 0 0
0 0 0 1
1 1
";
    assert_eq!(run_bin_with_stdin("s1_m2_l03_t03", map1), "7 2\n");

    let corner_top_left = "\
1 1 0 0
1 0 0 0
0 0 0 0
0 0 0 0
0 0
";
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t03", corner_top_left),
        "3 2\n"
    );

    let corner_bottom_right = "\
0 0 0 0
0 0 0 0
0 0 0 1
0 0 1 1
3 3
";
    assert_eq!(
        run_bin_with_stdin("s1_m2_l03_t03", corner_bottom_right),
        "3 2\n"
    );

    let all_zeros = "\
0 0 0 0
0 0 0 0
0 0 0 0
0 0 0 0
2 2
";
    assert_eq!(run_bin_with_stdin("s1_m2_l03_t03", all_zeros), "0 0\n");

    let full_cross = "\
0 0 1 0
0 1 0 1
0 0 1 0
0 0 0 0
1 2
";
    assert_eq!(run_bin_with_stdin("s1_m2_l03_t03", full_cross), "4 4\n");
}
