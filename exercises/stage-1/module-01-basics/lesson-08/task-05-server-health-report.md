# Задача 1.8.5. Мини-модуль отчёта о здоровье узла

> **Урок:** 1.8. Функции: параметры, возврат значений и декомпозиция
> **Тип на Stepik:** Задача на программирование (проверка `stdout`)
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

Функция `main()` уже проверяет три узла.

## Формат ввода

Входных данных нет.

## Формат вывода

```text
#0001 | [O] | healthy=true  | cpu= 42% | temp=58 C
#0002 | [W] | healthy=false | cpu= 88% | temp=72 C
#0003 | [C] | healthy=false | cpu= 95% | temp=93 C
```

## Заготовка кода (Stepik)

```rust
// Реализуй is_node_healthy, alert_level и print_node_status

fn main() {
    print_node_status(1, 42, 58, 0);
    print_node_status(2, 88, 72, 1);
    print_node_status(3, 95, 93, 7);
}
```

## Открытый тест

**Ввод:** *(пусто)*

**Ожидаемый вывод:**
```text
#0001 | [O] | healthy=true  | cpu= 42% | temp=58 C
#0002 | [W] | healthy=false | cpu= 88% | temp=72 C
#0003 | [C] | healthy=false | cpu= 95% | temp=93 C
```
