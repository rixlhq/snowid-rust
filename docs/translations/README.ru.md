<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="Логотип SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID для Rust</h1>
  <p>Генератор Snowflake ID без блокировок.<br>Сортируемые по времени 64-битные ID, уникальные на всех узлах (по умолчанию до 1024).</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <b>Русский</b> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Быстрый старт

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

Здесь `1` — это идентификатор узла. Каждому одновременно работающему генератору задавайте свой номер, потому что два генератора с одинаковым идентификатором узла могут выдать одинаковые ID.

## Что внутри ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="Значение u64 151819733950271234 разбивается на 42-битную метку времени, 10-битный идентификатор узла и 12-битную последовательность. В Base62 тот же ID — BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Метка времени идёт первой, поэтому ID сортируются по времени создания. Каждую часть можно извлечь из ID:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Метки времени отсчитываются от 2024-01-01 UTC, и их хватит до 2163 года. Если хранить ID в знаковом 64-битном столбце, например `bigint` в PostgreSQL, они будут помещаться в него до 2093 года.

## Совместное использование генератора

Генератор потокобезопасен и не требует блокировок. Поместите его в `static` или `Arc`:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

ID, выдаваемые одним генератором, всегда возрастают.

## Base62

Base62 превращает ID в короткую строку из букв и цифр для URL и API. Это также позволяет избежать округления больших чисел в JavaScript.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Сейчас длина строки — 10 символов, а в 2030 году она вырастет до 11. Чтобы обойтись без аллокации в куче, используйте `generate_base62_array` или `generate_base62_into`.

## Пакетная генерация

Когда нужно много ID, заполняйте буфер одним вызовом:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Когда миллисекунда исчерпана

По умолчанию генератору доступно 4096 ID на каждую миллисекунду. Когда они заканчиваются, `generate` и `generate_batch` без ожидания переходят к следующей миллисекунде. ID остаются уникальными и упорядоченными, но при длительной нагрузке их метки времени могут опережать часы.

Если это неприемлемо, используйте методы `try`. Они никогда не опережают часы:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

match generator.try_generate() {
    Ok(id) => println!("{id}"),
    Err(_) => println!("this millisecond is full, try again shortly"),
}

let mut ids = [0u64; 1024];
let written = generator.try_generate_batch(&mut ids);
```

## Конфигурация

Узел и последовательность делят между собой 22 бита. Чем больше битов отведено узлам, тем меньше ID в миллисекунду:

| Биты узла | Узлы | ID в миллисекунду на узел |
| --- | --- | --- |
| 6 | 64 | 65 536 |
| 8 | 256 | 16 384 |
| **10 (по умолчанию)** | 1024 | 4096 |
| 12 | 4096 | 1024 |
| 16 | 65 536 | 64 |

```rust
use snowid::{SnowID, SnowIDConfig};

let config = SnowIDConfig::builder()
    .node_bits(8)
    .unwrap()
    .epoch(1_577_836_800_000) // 2020-01-01 UTC, in Unix milliseconds
    .build();

let generator = SnowID::with_config(1, config).unwrap();
```

Везде используйте одну и ту же конфигурацию. ID, созданные с другой эпохой или другим числом битов узла, нельзя корректно сравнивать или декодировать.

## Производительность

| Метод | Время |
| --- | --- |
| `generate` | 22 нс |
| `generate_base62_array` | 25 нс |
| `generate_base62` | 42 нс |
| `generate_batch`, 1024 ID | 430 нс |

<sub>Версия 3.1.0 на Apple M3 Pro, один поток.</sub>

Потоки, использующие один генератор, конкурируют за него. Когда 8 потоков создавали по 1024 ID каждый, с одним общим генератором на это ушло 446 мкс, а с отдельным генератором на каждый поток — 109 мкс. Если нужна такая скорость, дайте каждому потоку собственный генератор и идентификатор узла.

Запустить бенчмарки на своём оборудовании можно командой `cargo bench`.

## Связанные проекты

SnowID создаёт [Rixl](https://rixl.com) — медиаинфраструктура для видео, изображений и лент контента. Тот же формат ID доступен для [PostgreSQL](https://github.com/rixlhq/snowid-postgres) и [Go](https://github.com/rixlhq/snowid-go).

Подробнее: [документация по API](https://docs.rs/snowid), [примеры](https://github.com/rixlhq/snowid-rust/tree/main/examples), [журнал изменений](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) и [мутационное тестирование](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Распространяется по [лицензии MIT](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Это перевод; самая актуальная версия — [английский README](../../README.md).
