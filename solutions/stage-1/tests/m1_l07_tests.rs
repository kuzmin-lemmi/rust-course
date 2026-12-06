use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_loops_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t01"));
    assert_eq!(stdout, "Первое число (n*n > 20): 5\nСумма от 1 до 6: 21\n");
}

#[test]
fn task_02_loop_backoff_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l07_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "16\n500\n"),
        "Подобранный буфер: 512 МБ\nУдвоений: 5\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "64\n64\n"),
        "Подобранный буфер: 64 МБ\nУдвоений: 0\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "10\n25\n"),
        "Подобранный буфер: 40 МБ\nУдвоений: 2\n"
    );
}

#[test]
fn task_03_range_events_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l07_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "20\n3\n"),
        concat!(
            "Рабочих пакетов: 15\n",
            "Сумма ID: 150\n",
            "Запуск через 3...\n",
            "Запуск через 2...\n",
            "Запуск через 1...\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "8\n2\n"),
        concat!(
            "Рабочих пакетов: 6\n",
            "Сумма ID: 24\n",
            "Запуск через 2...\n",
            "Запуск через 1...\n"
        )
    );
}

#[test]
fn task_04_while_drain_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l07_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "135\n30\n"),
        "Тактов обработки: 5\nПоследняя пачка: 15\nОсталось в очереди: 0\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "90\n30\n"),
        "Тактов обработки: 3\nПоследняя пачка: 30\nОсталось в очереди: 0\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "0\n10\n"),
        "Тактов обработки: 0\nПоследняя пачка: 0\nОсталось в очереди: 0\n"
    );
}

#[test]
fn task_05_labeled_search_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l07_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "5\n12\n"),
        "Найдена пара: 3 x 4\nВыполнено проверок: 14\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "4\n6\n"),
        "Найдена пара: 2 x 3\nВыполнено проверок: 7\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n20\n"),
        "Найдена пара: 0 x 0\nВыполнено проверок: 9\n"
    );
}
