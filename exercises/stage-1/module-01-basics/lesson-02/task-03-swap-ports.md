# Задача 1.2.3. Обмен резервного и основного порта

> **Урок:** 1.2. Переменные, неизменяемость и затенение
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 5 минут)

## Условие

На вход подаются два номера портов: основной `primary_port` и резервный `backup_port`. При переключении на резерв их значения нужно **поменять местами** через временную переменную `temp`.

Программа должна:
1. Вывести начальное состояние: `До: primary=<primary_port>, backup=<backup_port>`.
2. Поменять значения `primary_port` и `backup_port` местами через временную переменную `temp`.
3. Вывести новое состояние: `После: primary=<primary_port>, backup=<backup_port>`.

## Формат ввода

Две строки:
1. Целое число `primary_port` (`i32`).
2. Целое число `backup_port` (`i32`).

## Формат вывода

Ровно две строки по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

fn main() {
    // Чтение входных данных (готовый блок)
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut primary_port: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let mut backup_port: i32 = input.trim().parse().unwrap();

    println!("До: primary={primary_port}, backup={backup_port}");

    // Поменяй значения primary_port и backup_port местами через временную переменную

    println!("После: primary={primary_port}, backup={backup_port}");
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
8080
9090
```
- Вывод:
```text
До: primary=8080, backup=9090
После: primary=9090, backup=8080
```

**Тест 2**
- Ввод:
```text
443
8443
```
- Вывод:
```text
До: primary=443, backup=8443
После: primary=8443, backup=443
```
