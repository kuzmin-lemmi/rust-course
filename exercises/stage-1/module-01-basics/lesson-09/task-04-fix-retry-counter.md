# Задача 1.9.4. Счётчик повторов без ошибок и предупреждений

> **Урок:** 3.5 (1.9). Чтение ошибок `rustc` и советы `clippy`
> **Тип на Stepik:** Задача на программирование — починка `rustc` + рефакторинг `clippy` (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (итоговый микро-тренажёр урока, 5–6 минут)

## Условие

На вход подаются стартовая задержка `delay` (`u32`, `> 0`) и порог `limit` (`u32`). Программа должна удваивать `delay`, пока она меньше `limit`, считать число шагов и выводить итоговый отчёт.

В заготовке одновременно:
1. Ошибка `E0571`: попытка вернуть значение через `break delay;` из цикла `while` — замени `while` на `loop`.
2. Ошибка `E0384`: счётчик `steps` объявлен без `mut`, хотя увеличивается на каждом шаге.
3. Советы `clippy`: упрости `reached_limit` (убери `if ... { return true; } else { return false; }`).

Почини ошибки компиляции и причеши код так, чтобы он собирался чисто и проходил все тесты.

## Формат ввода

Две строки: `delay` (`u32`, `> 0`) и `limit` (`u32`).

## Формат вывода

Три строки строго по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

fn reached_limit(delay: u32, limit: u32) -> bool {
    if (delay >= limit) {
        return true;
    } else {
        return false;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut delay: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let limit: u32 = input.trim().parse().unwrap();

    let steps: u32 = 0;
    let final_delay = while true {
        if reached_limit(delay, limit) {
            break delay;
        }
        delay *= 2;
        steps += 1;
    };

    println!("Итоговая задержка: {final_delay} мс");
    println!("Шагов: {steps}");
    println!("Достигнут предел: {}", reached_limit(final_delay, limit));
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
100
500
```
- Вывод:
```text
Итоговая задержка: 800 мс
Шагов: 3
Достигнут предел: true
```

**Тест 2**
- Ввод:
```text
500
500
```
- Вывод:
```text
Итоговая задержка: 500 мс
Шагов: 0
Достигнут предел: true
```
