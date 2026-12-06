# Задача 1.8.2. Ранний `return`: калькулятор скорости загрузки

> **Урок:** 1.8. Функции: параметры, возврат значений и декомпозиция
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 4–5 минут)

## Условие

Напиши функцию `download_speed_mbps(megabytes: f64, seconds: f64) -> f64` с doc-комментарием `///`:

1. Если `megabytes <= 0.0 || seconds <= 0.0`, сразу верни `0.0` через ранний `return 0.0;` (это защитит от деления на ноль и некорректных данных).
2. Иначе верни скорость в мегабитах в секунду: `(megabytes * 8.0) / seconds` (без `;` и без `return`).

Функция `main()` уже считывает `megabytes` и `seconds` из `stdin` и печатает результат.

## Формат ввода

Две строки: `megabytes` (`f64`) и `seconds` (`f64`).

## Формат вывода

```text
Скорость: <значение:.2> Мбит/с
```

## Заготовка кода (Stepik)

```rust
use std::io;

// Напиши функцию download_speed_mbps(megabytes: f64, seconds: f64) -> f64

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let megabytes: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let seconds: f64 = input.trim().parse().unwrap();

    println!(
        "Скорость: {:.2} Мбит/с",
        download_speed_mbps(megabytes, seconds)
    );
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
100.0
8.0
```
- Вывод:
```text
Скорость: 100.00 Мбит/с
```

**Тест 2**
- Ввод:
```text
100.0
0.0
```
- Вывод:
```text
Скорость: 0.00 Мбит/с
```

**Тест 3**
- Ввод:
```text
-10.0
5.0
```
- Вывод:
```text
Скорость: 0.00 Мбит/с
```
