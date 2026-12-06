# Задача 1.8.4. Функция суммарной паузы повторов

> **Урок:** 1.8. Функции: параметры, возврат значений и декомпозиция
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 6 минут)

## Условие

Напиши функцию `total_backoff_ms(attempts: u32, base_ms: u32, max_ms: u32) -> u32`, которая считает суммарное время ожидания перед повторными запросами к серверу:

1. Если `attempts == 0`, сразу верни `0` через ранний `return 0;`.
2. Стартовая задержка `delay` равна `base_ms`, но не больше `max_ms`.
3. В цикле `for _ in 0..attempts`:
   - прибавь `delay` к накопленной сумме `total`;
   - удвой `delay` безопасно через `delay.saturating_mul(2)`, но не давай задержке превысить `max_ms`.
4. Верни `total`.

Функция `main()` уже считывает три параметра из `stdin` и печатает результат.

## Формат ввода

Три строки: `attempts` (`u32`), `base_ms` (`u32`), `max_ms` (`u32`).

## Формат вывода

```text
Суммарная пауза: <число> мс
```

## Заготовка кода (Stepik)

```rust
use std::io;

// Реализуй total_backoff_ms(attempts: u32, base_ms: u32, max_ms: u32) -> u32

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let attempts: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let base_ms: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let max_ms: u32 = input.trim().parse().unwrap();

    println!(
        "Суммарная пауза: {} мс",
        total_backoff_ms(attempts, base_ms, max_ms)
    );
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
0
100
1000
```
- Вывод:
```text
Суммарная пауза: 0 мс
```

**Тест 2**
- Ввод:
```text
3
100
1000
```
- Вывод:
```text
Суммарная пауза: 700 мс
```

**Тест 3**
- Ввод:
```text
5
200
500
```
- Вывод:
```text
Суммарная пауза: 2100 мс
```
