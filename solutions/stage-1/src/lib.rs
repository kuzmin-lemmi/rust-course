//! Эталонные решения и вспомогательные утилиты тестирования для Ступени 1.

use std::io::Write;
use std::process::{Command, Stdio};

/// Запускает бинарник без входных данных и возвращает его `stdout`.
pub fn run_bin(path: &str) -> String {
    let output = Command::new(path)
        .output()
        .expect("не удалось запустить бинарник");
    assert!(
        output.status.success(),
        "процесс завершился с ошибкой: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}

/// Запускает бинарник, подаёт `stdin_data` на стандартный ввод и возвращает `stdout`.
pub fn run_bin_with_stdin(path: &str, stdin_data: &str) -> String {
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("не удалось запустить бинарник");

    child
        .stdin
        .as_mut()
        .expect("не удалось открыть stdin")
        .write_all(stdin_data.as_bytes())
        .expect("не удалось записать в stdin");

    let output = child
        .wait_with_output()
        .expect("не удалось дождаться завершения процесса");
    assert!(
        output.status.success(),
        "процесс завершился с ошибкой: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("некорректный UTF-8")
}
