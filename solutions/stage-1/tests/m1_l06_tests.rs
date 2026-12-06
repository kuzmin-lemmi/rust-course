use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_if_expr_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t01"));
    assert_eq!(stdout, "Режим: retry\nБонус: 0\nСкидка: 0%\n");
}

#[test]
fn task_02_cpu_temp_classifier_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t02"));
    assert_eq!(
        stdout,
        concat!(
            "Температура: 88 C\n",
            "Зона: горячий\n",
            "Кулер: 85%\n",
            "Троттлинг: false\n"
        )
    );
}

#[test]
fn task_03_delivery_tariff_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t03"));
    assert_eq!(
        stdout,
        concat!(
            "Заказ: 3400.00 руб.\n",
            "Доставка: 750.00 руб.\n",
            "Итого: 4150.00 руб.\n"
        )
    );
}

#[test]
fn task_04_http_status_router_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t04"));
    assert_eq!(
        stdout,
        concat!(
            "Код: 429\n",
            "Категория: 4xx Ошибка клиента\n",
            "Повторить запрос: true\n",
            "Пауза перед повтором: 5000 мс\n"
        )
    );
}

#[test]
fn task_05_tariff_plan_picker_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l06_t05"));
    assert_eq!(
        stdout,
        concat!(
            "Тариф: Team [регион E]\n",
            "База с регионом: 4800.00 руб./мес\n",
            "К оплате: 4080.00 руб./мес\n"
        )
    );
}
