use stage1_solutions::{run_bin, run_bin_with_stdin};

#[test]
fn task_01_fix_auth_flags_output() {
    let stdout = run_bin(env!("CARGO_BIN_EXE_s1_m1_l04_t01"));
    assert_eq!(stdout, "Роль: A\nАктивен: true\nМожно деплоить: true\n");
}

#[test]
fn task_02_access_control_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l04_t02");
    assert_eq!(
        run_bin_with_stdin(bin, "true\nfalse\nfalse\n85\n3\n0\n120\n"),
        concat!(
            "Чтение: true\n",
            "Редактирование: true\n",
            "Нужна проверка: true\n",
            "Нагрузка в норме: false\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "true\ntrue\nfalse\n40\n5\n4\n200\n"),
        concat!(
            "Чтение: true\n",
            "Редактирование: true\n",
            "Нужна проверка: false\n",
            "Нагрузка в норме: true\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "true\nfalse\ntrue\n95\n0\n2\n300\n"),
        concat!(
            "Чтение: false\n",
            "Редактирование: false\n",
            "Нужна проверка: false\n",
            "Нагрузка в норме: false\n"
        )
    );
}

#[test]
fn task_03_char_classifier_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l04_t03");
    assert_eq!(
        run_bin_with_stdin(bin, "7\n"),
        "7 | цифра: true | буква: false | UTF-8: 1 | U+0037\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "Ж\n"),
        "Ж | цифра: false | буква: true | UTF-8: 2 | U+0416\n"
    );
    assert_eq!(
        run_bin_with_stdin(bin, "🦀\n"),
        "🦀 | цифра: false | буква: false | UTF-8: 4 | U+1F980\n"
    );
}

#[test]
fn task_04_packet_report_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l04_t04");
    assert_eq!(
        run_bin_with_stdin(bin, "42\n2623\n45\n3.3189\n"),
        concat!(
            "Устройство: DEV-0042\n",
            "Статус: 0xA3F (0a3f)\n",
            "Флаги: 00101101\n",
            "Напряжение: 3.32 В\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "7\n255\n15\n5.004\n"),
        concat!(
            "Устройство: DEV-0007\n",
            "Статус: 0xFF (00ff)\n",
            "Флаги: 00001111\n",
            "Напряжение: 5.00 В\n"
        )
    );
}

#[test]
fn task_05_alert_dashboard_output() {
    let bin = env!("CARGO_BIN_EXE_s1_m1_l04_t05");
    assert_eq!(
        run_bin_with_stdin(bin, "7\nE\n78.46\n84\nfalse\n503\n"),
        concat!(
            "Узел: #0007 [E] (валидный регион: true)\n",
            "| Параметр |Значение|     Код|\n",
            "|Темп.     |  78.5 C|       -|\n",
            "|Нагрузка  |     84%|     1F7|\n",
            "Тревога: true\n"
        )
    );
    assert_eq!(
        run_bin_with_stdin(bin, "12\ne\n62.1\n45\ntrue\n200\n"),
        concat!(
            "Узел: #0012 [e] (валидный регион: false)\n",
            "| Параметр |Значение|     Код|\n",
            "|Темп.     |  62.1 C|       -|\n",
            "|Нагрузка  |     45%|      C8|\n",
            "Тревога: false\n"
        )
    );
}
