# Код к книге «Rust для эпохи агентов»

[![CI](https://github.com/asaptf/rust-book-code-ru/actions/workflows/ci.yml/badge.svg)](https://github.com/asaptf/rust-book-code-ru/actions/workflows/ci.yml)

Все примеры из книги Андрея Сапунова. Каждый пример собирается и проходит тесты
на Linux, macOS и Windows: это проверяет CI при каждом изменении.

## Как запустить

Нужен Rust, установленный через rustup (глава 1). Версия компилятора зафиксирована
в `rust-toolchain.toml`, rustup поставит её сам при первом запуске.

```bash
git clone https://github.com/asaptf/rust-book-code-ru.git
cd rust-book-code-ru
cargo run -p ferris-walk      # запустить один пример
cargo run -p word-freq -- word-freq/beach.txt   # пример с аргументом
cargo run -p cinema -- 4      # посадить в кино компанию из четырёх
cargo test --workspace        # все тесты
cargo clippy --workspace      # линтер
```

## Примеры по главам

| Глава | Папка | Что внутри |
|---|---|---|
| 1. Рабочее место | `ferris-walk` | Первый проект: проверяем установку |
| 2. Редактор, который знает Rust | `ferris-walk` | Тот же проект: подсказки типов, тесты и отладчик в IDE |
| 3. Rust вместе с агентом | `beach-map` | Разбор координат: типы и тесты написал человек, реализацию — агент |
| 4. Hello, cargo | `word-freq` | Самые частые слова в файле: зависимость, библиотека и программа, debug и release |
| 5. Переменные, типы, выражения | `split-bill` | Делим счёт: копейки в `u64`, переполнение, `as` против `TryFrom`; примеры `overflow` и `casts` |
| 6. Функции и управление потоком | `cinema` | Рассаживаем компанию в кинозале: `if` и `loop` как выражения, метки циклов, ранний выход, тип `!`; пример `labels` |
| 7. Владение | `multiplex` | Залы любого размера на `Vec`: перемещение, `Clone`, возврат владения при неудаче; примеры `sizes`, `drop_order`, `exit_buffer` |
| 8. Заимствование | `box-office` | Касса с несколькими залами: `&` и `&mut`, перенос зрителей между залами в два шага; пример `split` |
| 9. Строки и срезы | `marquee` | Табло над кассой: `String` и `&str`, UTF-8, срезы, `Cow`; примеры `lengths`, `concat` |
| 10. Структуры и методы | `showtime` | Сеанс: `Hall`, `Show`, сборщик `ShowBuilder`, деньги `Money` как newtype |
| 11. Перечисления и `match` | `tickets` | Виды билетов и состояния мест: `enum`, исчерпывающий `match`, `Option` |
| 12. Ошибки | `orders` | Заказы из файла: `Result`, `?`, свои ошибки на `thiserror`, `anyhow` в `main` |
| 13. Коллекции | `bookings` | Афиша, брони и лист ожидания: `BTreeMap`, `HashMap`, `HashSet`, `VecDeque` |
| 14. Модули, крейты, видимость | `theater` | Зал, разложенный по модулям: `mod`, `pub(crate)`, `pub use`, `#[non_exhaustive]` |
| 15. Обобщения и трейты | `tariffs` | Чек на билеты, буфет и комбо: свой трейт, обобщённые функции, `Add`, `Sum`, `FromStr` |
| 16. Трейт-объекты и диспетчеризация | `till` | Смешанный чек: `Box<dyn Item>`, размеры толстых указателей, перечисление вместо трейт-объекта |
| 17. Время жизни | `afisha` | Расписание без копий: структура со ссылками, элизия, `OwnedSession` |

## Как устроен репозиторий

- Один Cargo workspace: `Cargo.toml` в корне перечисляет все примеры, общая папка
  `target/` лежит рядом с ним.
- Общие правила линтеров заданы в `[workspace.lints]` корневого `Cargo.toml`.
- `rust-toolchain.toml` — версия компилятора, `rustfmt.toml` — настройки форматирования.
- `.github/workflows/ci.yml` — конвейер CI. Его мы разбираем в части VII.
- `AGENTS.md` — правила для ИИ-агентов, которые работают с этим кодом (глава 3).
  `CLAUDE.md` подключает его для Claude Code.

Нашли ошибку? Откройте issue.
