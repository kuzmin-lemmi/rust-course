use std::process::Command;

#[test]
fn task_01_system_banner_output() {
    let exe = env!("CARGO_BIN_EXE_s1_m1_l01_t01");
    let output = Command::new(exe)
        .output()
        .expect("не удалось запустить бинарник s1_m1_l01_t01");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("некорректный UTF-8");
    assert_eq!(stdout, "Система: RustBench\nВерсия: 1\nСтатус: \"OK\"\n");
}

#[test]
fn task_02_fix_first_run_output() {
    let exe = env!("CARGO_BIN_EXE_s1_m1_l01_t02");
    let output = Command::new(exe)
        .output()
        .expect("не удалось запустить бинарник s1_m1_l01_t02");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("некорректный UTF-8");
    assert_eq!(stdout, "Запуск проверки...\nЭтап: 1\nГотово!\n");
}

#[test]
fn task_03_json_log_line_output() {
    let exe = env!("CARGO_BIN_EXE_s1_m1_l01_t03");
    let output = Command::new(exe)
        .output()
        .expect("не удалось запустить бинарник s1_m1_l01_t03");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("некорректный UTF-8");
    assert_eq!(
        stdout,
        "[LOG] {\"event\": \"ping\", \"code\": 200}\n[OK] готово\n"
    );
}
