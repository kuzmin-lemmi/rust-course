# Задача 1.4.2. Проверка прав доступа по флагам

> **Урок:** 1.4. Логический тип `bool`, символы `char` и форматированный вывод
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 5 минут)

## Условие

Сервер получает 7 параметров (они уже считываются в заготовке): `is_authenticated`, `is_admin`, `is_banned` (`bool`), а также `trust_score`, `failed_logins`, `active_nodes`, `pending_requests` (`u32`). Вычисли четыре логические переменные (`bool`):

1. `can_read` — пользователь авторизован (`is_authenticated`) **и** не заблокирован (`!is_banned`).
2. `can_edit` — есть право на чтение (`can_read`) **и** пользователь либо администратор (`is_admin`), либо имеет рейтинг доверия `trust_score >= 80`.
3. `needs_review` — пользователь **не** администратор **и** при этом у него `failed_logins >= 3` **или** `trust_score < 50`.
4. `load_ok` — в кластере есть хотя бы один активный узел (`active_nodes > 0`) **и** нагрузка на узел не превышает `100` (`pending_requests / active_nodes <= 100`). Помни про порядок проверок и ленивое вычисление `&&`, чтобы избежать деления на ноль.

Выведи ровно четыре строки по образцу ниже.

## Формат ввода

Семь строк:
1–3. `bool` (`true` или `false`): `is_authenticated`, `is_admin`, `is_banned`.
4–7. `u32`: `trust_score`, `failed_logins`, `active_nodes`, `pending_requests`.

## Формат вывода

Ровно четыре строки по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

fn main() {
    // Чтение входных данных (готовый блок)
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let is_authenticated: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_admin: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_banned: bool = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let trust_score: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let failed_logins: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let active_nodes: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let pending_requests: u32 = input.trim().parse().unwrap();

    // Вычисли can_read, can_edit, needs_review и load_ok
    // и выведи 4 строки отчёта
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
true
false
false
85
3
0
120
```
- Вывод:
```text
Чтение: true
Редактирование: true
Нужна проверка: true
Нагрузка в норме: false
```

**Тест 2**
- Ввод:
```text
true
true
false
40
5
4
200
```
- Вывод:
```text
Чтение: true
Редактирование: true
Нужна проверка: false
Нагрузка в норме: true
```
