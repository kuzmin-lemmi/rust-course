# Урок 3.5 (1.9). Чтение ошибок `rustc` и советы `clippy`

> **Статус:** Готов (код, ошибки `rustc 1.100.1`, `clippy 0.1.100`, `cargo test` и `cargo fmt` проверены)
> **Модуль:** Модуль 3. Выражения, ветвления, циклы и функции
> **Цель урока:** научиться спокойно читать диагностику `rustc`, пользоваться `rustc --explain`, разбирать каскады ошибок и приводить код в идиоматичный вид по советам `cargo clippy`.
> **Новые термины:** диагностика компилятора (`compiler diagnostics`), каскад ошибок (`error cascade`), линтер (`clippy`), `rustc --explain`, `clippy::needless_return`, `clippy::needless_bool`.

---

Полная версия для Stepik (12 шагов: 4 шага теории и разбора каскада ошибок, 3 квиза, 4 задачи на код на Rust, итоговый шаг) синхронизирована с рабочей копией курса `course-310251` (`lesson/2771283`).

## Задачи урока и эталонные решения

- **Задача 1.9.1:** [Разбери каскад ошибок](../../../exercises/stage-1/module-01-basics/lesson-09/task-01-fix-cascade.md) *(эталон: [`s1_m1_l09_t01.rs`](../../../solutions/stage-1/src/bin/s1_m1_l09_t01.rs))*.
- **Задача 1.9.2:** [Причеши код по советам `clippy`](../../../exercises/stage-1/module-01-basics/lesson-09/task-02-clippy-cleanup.md) *(эталон: [`s1_m1_l09_t02.rs`](../../../solutions/stage-1/src/bin/s1_m1_l09_t02.rs))*.
- **Задача 1.9.3:** [Почини валидатор портов по `rustc`](../../../exercises/stage-1/module-01-basics/lesson-09/task-03-fix-port-validator.md) *(эталон: [`s1_m1_l09_t03.rs`](../../../solutions/stage-1/src/bin/s1_m1_l09_t03.rs))*.
- **Задача 1.9.4:** [Счётчик повторов без ошибок и предупреждений](../../../exercises/stage-1/module-01-basics/lesson-09/task-04-fix-retry-counter.md) *(эталон: [`s1_m1_l09_t04.rs`](../../../solutions/stage-1/src/bin/s1_m1_l09_t04.rs))*.

Автотесты: [`m1_l09_tests.rs`](../../../solutions/stage-1/tests/m1_l09_tests.rs).
