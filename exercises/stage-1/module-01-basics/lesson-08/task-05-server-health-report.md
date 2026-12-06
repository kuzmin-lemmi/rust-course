# Задача 1.8.5. Мини-модуль отчёта о здоровье узла

> **Урок:** 1.8. Функции: параметры, возврат значений и декомпозиция
> **Тип на Stepik:** Задача на программирование (`stdin` → `stdout`)
> **Уровень:** Уровень 1 (итоговый микро-тренажёр урока, 6–7 минут)

## Условие

Собери мини-модуль мониторинга из трёх функций:

1. `fn is_node_healthy(cpu_pct: u8, temp_c: i32, errors: u32) -> bool` — возвращает `true`, только если `cpu_pct < 85 && temp_c < 80 && errors == 0`.
2. `fn alert_level(cpu_pct: u8, temp_c: i32, errors: u32) -> char`:
   - если `temp_c >= 90 || errors >= 5` → `'C'` (критический);
   - если `!is_node_healthy(cpu_pct, temp_c, errors)` → `'W'` (предупреждение);
   - иначе → `'O'` (норма).
3. `fn print_node_status(id: u16, cpu_pct: u8, temp_c: i32, errors: u32)` (возвращает `()`): вызывает первые две функции и печатает строку строго по шаблону:
   ```rust
   println!("#{id:04} | [{level}] | healthy={healthy:<5} | cpu={cpu_pct:>3}% | temp={temp_c:>2} C");
   ```

Функция `main()` уже считывает параметры узла из `stdin` и вызывает `print_node_status`.

## Формат ввода

Четыре строки: `id` (`u16`), `cpu_pct` (`u8`), `temp_c` (`i32`), `errors` (`u32`).

## Формат вывода

Одна строка строго по образцу из тестов.

## Заготовка кода (Stepik)

```rust
use std::io;

// Реализуй is_node_healthy, alert_level и print_node_status

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let id: u16 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let cpu_pct: u8 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let temp_c: i32 = input.trim().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let errors: u32 = input.trim().parse().unwrap();

    print_node_status(id, cpu_pct, temp_c, errors);
}
```

## Открытые тесты

**Тест 1**
- Ввод:
```text
1
42
58
0
```
- Вывод:
```text
#0001 | [O] | healthy=true  | cpu= 42% | temp=58 C
```

**Тест 2**
- Ввод:
```text
2
88
72
1
```
- Вывод:
```text
#0002 | [W] | healthy=false | cpu= 88% | temp=72 C
```

**Тест 3**
- Ввод:
```text
3
95
93
7
```
- Вывод:
```text
#0003 | [C] | healthy=false | cpu= 95% | temp=93 C
```
