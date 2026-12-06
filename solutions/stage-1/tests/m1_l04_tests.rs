use std::process::Command;

fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

#[test]
fn task_01_fix_auth_flags_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t01"));
    assert_eq!(stdout, "Роль: A\nАктивен: true\nМожно деплоить: true\n");
}

#[test]
fn task_02_access_control_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t02"));
    assert_eq!(
        stdout,
        concat!(
            "Чтение: true\n",
            "Редактирование: true\n",
            "Нужна проверка: true\n",
            "Нагрузка в норме: false\n"
        )
    );
}

#[test]
fn task_03_char_classifier_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t03"));
    assert_eq!(
        stdout,
        concat!(
            "7 | цифра: true | буква: false | UTF-8: 1 | U+0037\n",
            "Ж | цифра: false | буква: true | UTF-8: 2 | U+0416\n",
            "🦀 | цифра: false | буква: false | UTF-8: 4 | U+1F980\n"
        )
    );
}

#[test]
fn task_04_packet_report_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t04"));
    assert_eq!(
        stdout,
        concat!(
            "Устройство: DEV-0042\n",
            "Статус: 0xA3F (0a3f)\n",
            "Флаги: 00101101\n",
            "Напряжение: 3.32 В\n"
        )
    );
}

#[test]
fn task_05_alert_dashboard_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t05"));
    assert_eq!(
        stdout,
        concat!(
            "Узел: #0007 [E] (валидный регион: true)\n",
            "| Параметр |Значение|     Код|\n",
            "|Темп.     |  78.5 C|       -|\n",
            "|Нагрузка  |     84%|     1F7|\n",
            "Тревога: true\n"
        )
    );
}
