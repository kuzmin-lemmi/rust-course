# Задача 1.2.5. Движение баланса с комиссией

> **Урок:** 1.2. Переменные, неизменяемость и затенение
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (сюжетный микро-тренажёр, 5 минут)

## Условие

На вход подаются четыре целых числа (`i32`): стартовый `balance`, сумма пополнения `deposit`, стоимость заказа `order_cost` и комиссия `service_fee` (последняя должна оставаться **неизменяемой**).

Проведи операции по счёту и выведи четыре строки отчёта:
1. `Старт: <balance>`
2. Пополни `balance` на `deposit` и выведи `После пополнения: <balance>`.
3. Спиши `order_cost` и выведи `После заказа: <balance>`.
4. Спиши `service_fee` и выведи `Итог: <balance> (комиссия: <service_fee>)`.

## Формат ввода

Четыре строки — целые числа `balance`, `deposit`, `order_cost`, `service_fee` (`i32`).

## Формат вывода

Ровно четыре строки по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

fn main() {
    // Чтение входных данных (готовый блок)
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut balance: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let deposit: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let order_cost: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let service_fee: i32 = input.trim().parse().unwrap();

    // Проведи операции по счёту и выведи 4 строки отчёта
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
1000
350
420
30
```
- Вывод:
```text
Старт: 1000
После пополнения: 1350
После заказа: 930
Итог: 900 (комиссия: 30)
```

**Тест 2**
- Ввод:
```text
500
100
200
15
```
- Вывод:
```text
Старт: 500
После пополнения: 600
После заказа: 400
Итог: 385 (комиссия: 15)
```
