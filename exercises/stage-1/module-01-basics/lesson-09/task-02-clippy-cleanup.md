# Задача 1.9.2. Причеши код по советам `clippy`

> **Урок:** 3.5 (1.9). Чтение ошибок `rustc` и советы `clippy`
> **Тип на Stepik:** Задача на программирование — рефакторинг по советам `clippy` (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 4–5 минут)

## Условие

Код ниже уже собирается, но в нём сразу **четыре** лишние конструкции, на которые ругаются `rustc` и `cargo clippy`:
- лишние круглые скобки вокруг условия `if` (`unused_parens`);
- ветвление `if ... { return true; } else { return false; }` вместо прямого возврата логического выражения (`clippy::needless_bool` и `clippy::needless_return`);
- лишнее слово `return` в последней строке `calc_cooldown_ms` (`clippy::needless_return`);
- лишний `mut` у переменной `cooldown` (`unused_mut`).

Упрости код так, чтобы он стал чистым, идиоматичным для Rust и выдавал те же две строки отчёта.

## Формат ввода

Две строки: `cpu_pct` (`u8`) и `retries` (`u32`).

## Формат вывода

Две строки по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

fn is_high_load(cpu_pct: u8, retries: u32) -> bool {
    if (cpu_pct >= 80 || retries >= 3) {
        return true;
    } else {
        return false;
    }
}

fn calc_cooldown_ms(retries: u32) -> u32 {
    return retries * 250;
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let cpu_pct: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let retries: u32 = input.trim().parse().unwrap();

    let high = is_high_load(cpu_pct, retries);
    let mut cooldown = calc_cooldown_ms(retries);

    println!("Высокая нагрузка: {high}");
    println!("Пауза: {cooldown} мс");
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
85
1
```
- Вывод:
```text
Высокая нагрузка: true
Пауза: 250 мс
```

**Тест 2**
- Ввод:
```text
50
2
```
- Вывод:
```text
Высокая нагрузка: false
Пауза: 500 мс
```
