# Структура программы Comprehensive Rust

Источник: `src/SUMMARY.md` на ревизии `fe9f54e`.

## Rust Fundamentals, день 1

Утро:

- Hello, World: что такое Rust, преимущества, Playground.
- Types and Values: переменные, значения, арифметика, вывод типов.
  Упражнение: Fibonacci.
- Control Flow Basics: блоки и области видимости, `if`, `match`, циклы
  (`for`, `loop`), `break`/`continue` и метки, функции, макросы.
  Упражнение: Collatz Sequence.

День:

- Tuples and Arrays: массивы, кортежи, итерация по массиву, деструктуризация.
  Упражнение: Nested Arrays.
- References: разделяемые и исключительные ссылки, срезы, строки, висячие
  ссылки. Упражнение: Geometry.
- User-Defined Types: именованные и кортежные структуры, перечисления,
  псевдонимы типов, `const`, `static`. Упражнение: Elevator Events.

## День 2

Утро:

- Pattern Matching: неопровержимые образцы, сопоставление значений,
  деструктуризация структур и перечислений, `if let`, `while let`, `let else`.
  Упражнение: Expression Evaluation.
- Methods and Traits: методы, traits, реализация, супертрейты, ассоциированные
  типы, `derive`. Упражнение: Logger Trait.
- Generics: обобщённые функции, ограничения, обобщённые типы и traits,
  `impl Trait`, `dyn Trait`. Упражнение: Generic `min`.

День:

- Closures: синтаксис, захват, трейты замыканий. Упражнение: Log Filter.
- Standard Library Types: документация, `Option`, `Result`, `String`, `Vec`,
  `HashMap`. Упражнение: Counter.
- Standard Library Traits: сравнения, операторы, `From`/`Into`, приведения,
  `Read`/`Write`, `Default`. Упражнение: ROT13.

## День 3

Утро:

- Memory Management: обзор памяти программы, подходы к управлению, ownership,
  семантика перемещения, `Clone`, `Copy`, `Drop`.
  Упражнение: Builder Type.
- Smart Pointers: `Box<T>`, `Rc`, владеемые трейт-объекты.
  Упражнение: Binary Search Tree.

День:

- Borrowing: заимствование значения, проверка заимствований, ошибки
  заимствования, внутренняя изменяемость (`Cell`, `RefCell`).
  Упражнение: Wizard's Inventory.
- Lifetimes: заимствования в функциях, возврат заимствований, несколько
  заимствований, elision, времена жизни в структурах.
  Упражнение: Protobuf Parsing.

## День 4

Утро:

- Iterators: `Iterator`, вспомогательные методы, `enumerate`, `collect`,
  `IntoIterator`, итерация по ссылкам.
  Упражнение: Iterator Method Chaining.
- Modules: модули, иерархия файлов, видимость, инкапсуляция, `use`/`super`/`self`.
  Упражнение: Modules for a GUI Library.
- Testing: модульные тесты, другие виды тестов, линты и clippy.
  Упражнение: Luhn Algorithm.

День:

- Error Handling: паники, `Result`, оператор `?`, конверсии ошибок,
  совместимость типов ошибок, `thiserror`, `anyhow`.
  Упражнение: Rewriting with `Result`.
- Unsafe Rust: `unsafe`, сырые указатели, изменяемые статические переменные,
  объединения, небезопасные функции и traits, FFI.
  Упражнение: FFI Wrapper.

## Macros (2 дня)

Что такое макрос и как он работает, отличие от препроцессора C, виды макросов
(функциональные, derive, атрибутные), токены и деревья токенов, `macro_rules!`
с сопоставлением образцов, фрагментные спецификаторы, повторения, продвинутые
техники (опциональные и именованные параметры, внутренние правила, token
munchers, push-down аккумуляторы, TT bundling), гигиена макросов,
процедурные макросы на `proc_macro`, `proc_macro2`, `syn`, `quote`.

Упражнения: Saving Some Typing, Pair Macro, Generalized Operations,
Turtle Graphics, Turtle Graphics II, `Display` Derive.

## Android (полдня)

Сборка в AOSP, AIDL и сервисы, тестирование (GoogleTest, моки), логирование,
совместимость с C (bindgen), C++ (CXX bridge) и Java.

## Chromium (полдня)

Правила сборки, тестирование через `rust_gtest_interop`, совместимость с C++
через CXX, подключение сторонних крейтов, ревью и аудит зависимостей.

## Bare Metal (1 день)

`no_std` и `alloc`, микроконтроллеры (MMIO, PAC, HAL, type state,
`embedded-hal`, `probe-rs`), процессоры приложений (точка входа, встроенный
ассемблер, MMIO, драйвер UART, `safe-mmio`, логирование, исключения,
`aarch64-rt`), полезные крейты. Упражнения: Compass, RTC Driver.

## Concurrency (1 день)

Утро: потоки, в том числе scoped, каналы, `Send` и `Sync`, разделяемое
состояние (`Arc`, `Mutex`). Упражнения: Dining Philosophers, Multi-threaded
Link Checker.

День: `async`/`await`, futures, конечный автомат, рантаймы (Tokio), задачи,
асинхронные каналы, `join`, `select`, ловушки (блокировка исполнителя, `Pin`,
async traits, отмена). Упражнения: Dining Philosophers, Broadcast Chat.

## Idiomatic Rust (2 дня, в разработке)

- Основы проектирования API: документация, предсказуемость, соглашения об
  именовании, реализация стандартных трейтов.
- Использование системы типов: newtype, RAII и drop guards, extension traits,
  typestate, инварианты через borrow checker, token types, `PhantomData`.
- Полиморфизм: generics, enums, `dyn`, выбор между ними.
- Переход от ООП: отсутствие наследования, композиция.

Заявленный план модуля включает также «Don't fight the borrow checker»
(owned и view типы, `Cow`, деревья владения) и обработку ошибок
(восстановление против отчёта, цепочки ошибок, `thiserror`, `anyhow`).

## Unsafe Deep Dive (2 дня, ранняя стадия)

Ментальная модель unsafe, пред- и постусловия, правила soundness, жизненный
цикл памяти, инициализация и `MaybeUninit`, закрепление (`Pin`), FFI.
Упражнения: C library, C++ library.

## Чего в курсе нет

Проверено по дереву репозитория и оглавлению:

- WebAssembly: файлов с «wasm» в имени нет, в оглавлении темы нет.
- Десктопные приложения и Tauri.
- Работа с файлами и JSON как отдельная тема. `serde` упомянут только в
  Idiomatic Rust как пример трейта.
- Сетевое программирование как тема (есть только в упражнениях: link checker,
  чат).
- Асинхронность в основном курсе: она целиком в deep dive.
- Итоговый проект, объединяющий темы.
- Автоматическая проверка задач по вводу и выводу.
