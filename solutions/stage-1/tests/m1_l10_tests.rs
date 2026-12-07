use stage1_solutions::run_bin_with_stdin;

#[test]
fn task_01_retry_budget_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l10_t01");
    assert_eq!(
        run_bin_with_stdin(bin, "5\n100\n500\n1000\n"),
        "Выполнено попыток: 3\nПотрачено времени: 700 мс\nОстаток бюджета: 300 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "4\n200\n300\n2000\n"),
        "Выполнено попыток: 4\nПотрачено времени: 1100 мс\nОстаток бюджета: 900 мс\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n500\n1000\n300\n"),
        "Выполнено попыток: 0\nПотрачено времени: 0 мс\nОстаток бюджета: 300 мс\n"
    );
}

#[test]
fn task_02_buffer_stabilization_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l10_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "120\n20\n10\n"),
        "Шагов: 3\nИтоговая нагрузка: 15\nСтабилизирован: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "101\n10\n2\n"),
        "Шагов: 2\nИтоговая нагрузка: 43\nСтабилизирован: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "15\n20\n5\n"),
        "Шагов: 0\nИтоговая нагрузка: 15\nСтабилизирован: true\n"
    );
}

#[test]
fn task_03_failure_streak_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l10_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "7\n200\n503\n500\n502\n200\n504\n200\n"),
        "Всего сбоев: 4\nМакс. серия сбоев: 3\nАвария: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "4\n200\n500\n200\n502\n"),
        "Всего сбоев: 2\nМакс. серия сбоев: 1\nАвария: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n200\n201\n204\n"),
        "Всего сбоев: 0\nМакс. серия сбоев: 0\nАвария: false\n"
    );
}

#[test]
fn task_04_device_id_checksum_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l10_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "482194\n"),
        "Код: 482194\nОжидаемая контрольная: 4\nВалиден: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "482195\n"),
        "Код: 482195\nОжидаемая контрольная: 4\nВалиден: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "120003\n"),
        "Код: 120003\nОжидаемая контрольная: 3\nВалиден: true\n"
    );
}

#[test]
fn task_05_telemetry_analyzer_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l10_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "7\n3\n200\n50\n200\n53\n200\n62\n"),
        "Узел: #0007 | Статус: [O]\nПакетов: 3/3 (валидных)\nТемпература: средн. 55.0 C, макс. 62 C\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "12\n4\n200\n78\n503\n99\n200\n72\n200\n75\n"),
        "Узел: #0012 | Статус: [W]\nПакетов: 3/4 (валидных)\nТемпература: средн. 75.0 C, макс. 78 C\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "3\n3\n200\n92\n500\n40\n200\n88\n"),
        "Узел: #0003 | Статус: [C]\nПакетов: 2/3 (валидных)\nТемпература: средн. 90.0 C, макс. 92 C\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "9\n2\n500\n50\n200\n200\n"),
        "Узел: #0009 | Статус: [N]\nПакетов: 0/2 (валидных)\nТемпература: средн. 0.0 C, макс. 0 C\n"
    );
}
