# Задача 1.8.3. Декомпозиция расчёта заказа на три функции

> **Урок:** 1.8. Функции: параметры, возврат значений и декомпозиция
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (микро-тренажёр, 5–6 минут)

## Условие

Разбей расчёт цены заказа на три небольшие функции с doc-комментариями `///`:

1. `fn calc_subtotal(price: f64, qty: u32) -> f64` — возвращает базовую сумму `price * qty as f64`.
2. `fn calc_discount_pct(subtotal: f64, is_vip: bool) -> f64` — возвращает процент скидки:
   - если `is_vip && subtotal >= 3_000.0` → `15.0`;
   - если `is_vip || subtotal >= 5_000.0` → `10.0`;
   - иначе → `0.0`.
3. `fn calc_final_price(price: f64, qty: u32, is_vip: bool) -> f64` — вызывает `calc_subtotal` и `calc_discount_pct` и возвращает `subtotal * (1.0 - discount_pct / 100.0)`.

Функция `main()` уже считывает входные данные из `stdin` и печатает итог.

## Формат ввода

Три строки: `price` (`f64`), `qty` (`u32`), `is_vip` (`bool`).

## Формат вывода

```text
Итого: <значение:.2>
```

## Заготовка кода (Stepik)

```rust
use std::io;

// Реализуй calc_subtotal, calc_discount_pct и calc_final_price

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let price: f64 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let qty: u32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let is_vip: bool = input.trim().parse().unwrap();

    println!("Итого: {:.2}", calc_final_price(price, qty, is_vip));
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
1200.0
3
true
```
- Вывод:
```text
Итого: 3060.00
```

**Тест 2**
- Ввод:
```text
1500.0
4
false
```
- Вывод:
```text
Итого: 5400.00
```

**Тест 3**
- Ввод:
```text
800.0
2
false
```
- Вывод:
```text
Итого: 1600.00
```
