use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_if_expr_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t01"));
    assert_eq!(stdout, "Режим: retry\nБонус: 0\nСкидка: 0%\n");
}

#[test]
fn task_02_cpu_temp_classifier_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l06_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "88\n"),
        "Температура: 88 C\nЗона: горячий\nКулер: 85%\nТроттлинг: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "97\n"),
        "Температура: 97 C\nЗона: критический перегрев\nКулер: 100%\nТроттлинг: true\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "60\n"),
        "Температура: 60 C\nЗона: норма\nКулер: 50%\nТроттлинг: false\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "30\n"),
        "Температура: 30 C\nЗона: холодный\nКулер: 25%\nТроттлинг: false\n"
    );
}

#[test]
fn task_03_delivery_tariff_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l06_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "3400.0\n6.2\ntrue\n"),
        "Заказ: 3400.00 руб.\nДоставка: 750.00 руб.\nИтого: 4150.00 руб.\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "5500.0\n12.0\nfalse\n"),
        "Заказ: 5500.00 руб.\nДоставка: 0.00 руб.\nИтого: 5500.00 руб.\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "1200.0\n2.5\nfalse\n"),
        "Заказ: 1200.00 руб.\nДоставка: 250.00 руб.\nИтого: 1450.00 руб.\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "2000.0\n11.0\ntrue\n"),
        "Заказ: 2000.00 руб.\nДоставка: 950.00 руб.\nИтого: 2950.00 руб.\n"
    );
}

#[test]
fn task_04_http_status_router_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l06_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "429\n"),
        concat!(
            "Код: 429\n",
            "Категория: 4xx Ошибка клиента\n",
            "Повторить запрос: true\n",
            "Пауза перед повтором: 5000 мс\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "503\n"),
        concat!(
            "Код: 503\n",
            "Категория: 5xx Ошибка сервера\n",
            "Повторить запрос: true\n",
            "Пауза перед повтором: 1500 мс\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "200\n"),
        concat!(
            "Код: 200\n",
            "Категория: 2xx Успех\n",
            "Повторить запрос: false\n",
            "Пауза перед повтором: 0 мс\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "999\n"),
        concat!(
            "Код: 999\n",
            "Категория: Неизвестный код\n",
            "Повторить запрос: false\n",
            "Пауза перед повтором: 0 мс\n"
        )
    );
}

#[test]
fn task_05_tariff_plan_picker_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l06_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "6\n1500\ntrue\nE\n"),
        concat!(
            "Тариф: Team [регион E]\n",
            "База с регионом: 4800.00 руб./мес\n",
            "К оплате: 4080.00 руб./мес\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "12\n2000\nfalse\nU\n"),
        concat!(
            "Тариф: Enterprise [регион U]\n",
            "База с регионом: 12000.00 руб./мес\n",
            "К оплате: 12000.00 руб./мес\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "2\n500\ntrue\nU\n"),
        concat!(
            "Тариф: Starter [регион U]\n",
            "База с регионом: 1200.00 руб./мес\n",
            "К оплате: 1020.00 руб./мес\n"
        )
    );
}
