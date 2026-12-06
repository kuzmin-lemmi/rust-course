use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_loops_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t01"));
    assert_eq!(stdout, "Первое число (n*n > 20): 5\nСумма от 1 до 6: 21\n");
}

#[test]
fn task_02_loop_backoff_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t02"));
    assert_eq!(stdout, "Подобранный буфер: 512 МБ\nУдвоений: 5\n");
}

#[test]
fn task_03_range_events_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t03"));
    assert_eq!(
        stdout,
        concat!(
            "Рабочих пакетов: 15\n",
            "Сумма ID: 150\n",
            "Запуск через 3...\n",
            "Запуск через 2...\n",
            "Запуск через 1...\n"
        )
    );
}

#[test]
fn task_04_while_drain_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t04"));
    assert_eq!(
        stdout,
        concat!(
            "Тактов обработки: 5\n",
            "Последняя пачка: 15\n",
            "Осталось в очереди: 0\n"
        )
    );
}

#[test]
fn task_05_labeled_search_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l07_t05"));
    assert_eq!(stdout, "Найдена пара: 3 x 4\nВыполнено проверок: 14\n");
}
