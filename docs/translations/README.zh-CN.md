<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID 徽标" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>Rust 版 SnowID</h1>
  <p>无锁的 Snowflake ID 生成器。<br>时间有序的 64 位 ID，默认在最多 1,024 个节点间保持唯一。</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## 快速开始

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

这里的 `1` 是节点 ID。请给同时运行的每个生成器分配不同的编号，因为节点 ID 相同的两个生成器可能生成重复的 ID。

## ID 的构成

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="u64 类型的 151819733950271234 拆分为 42 位时间戳、10 位节点 ID 和 12 位序列号。同一个 ID 用 Base62 表示为 BDKpYLONVK。" src="../../assets/snowid-layout-light.svg" width="720">
</picture>

时间戳排在前面，因此 ID 会按创建时间排序。你可以从 ID 中解析出各个部分：

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

时间戳从 2024-01-01 UTC 起算，可用到 2163 年。如果把 ID 存入有符号 64 位列（例如 PostgreSQL 的 `bigint`），在 2093 年之前都能存得下。

## 共享生成器

生成器是线程安全的，无需加锁。可以把它放进 `static` 或 `Arc` 中：

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

同一个生成器产生的 ID 始终保持递增。

## Base62

Base62 会把 ID 转换成一串由字母和数字组成的短字符串，便于用在 URL 和 API 中。它还能避免大数字在 JavaScript 中被舍入。

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

目前字符串长度为 10 个字符，到 2030 年会增长到 11 个。如需避免堆分配，请使用 `generate_base62_array` 或 `generate_base62_into`。

## 批量生成

需要大量 ID 时，一次调用即可填满整个缓冲区：

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## 一毫秒内的 ID 用完时

默认情况下，每个生成器每毫秒有 4,096 个可用 ID。用完后，`generate` 和 `generate_batch` 不会等待，而是直接进入下一毫秒。ID 仍然唯一且有序，但在持续高负载下，它们的时间戳可能会超前于系统时钟。

如果无法接受这一点，请使用 `try` 系列方法。它们绝不会超前于系统时钟：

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

## 配置

节点和序列号共用 22 位。分配给节点的位越多，每毫秒可生成的 ID 就越少：

| 节点位数 | 节点数 | 每节点每毫秒 ID 数 |
| --- | --- | --- |
| 6 | 64 | 65,536 |
| 8 | 256 | 16,384 |
| **10（默认）** | 1,024 | 4,096 |
| 12 | 4,096 | 1,024 |
| 16 | 65,536 | 64 |

```rust
use snowid::{SnowID, SnowIDConfig};

let config = SnowIDConfig::builder()
    .node_bits(8)
    .unwrap()
    .epoch(1_577_836_800_000) // 2020-01-01 UTC, in Unix milliseconds
    .build();

let generator = SnowID::with_config(1, config).unwrap();
```

请在各处使用相同的配置。使用不同 epoch 或节点位数生成的 ID 无法正确比较或解码。

## 性能

| 方法 | 耗时 |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`（1,024 个 ID） | 430 ns |

<sub>版本 3.1.0，Apple M3 Pro，单线程。</sub>

多个线程共享一个生成器时会相互争用。8 个线程各生成 1,024 个 ID 时，共享一个生成器耗时 446 µs，而每个线程各用一个生成器耗时 109 µs。如果需要达到这样的速度，请为每个线程分配独立的生成器和节点 ID。

用 `cargo bench` 可以在你自己的硬件上运行基准测试。

## 相关项目

SnowID 由 [Rixl](https://rixl.com) 开发，Rixl 是面向视频、图片和信息流的媒体基础设施。同样的 ID 格式也有 [PostgreSQL](https://github.com/rixlhq/snowid-postgres) 和 [Go](https://github.com/rixlhq/snowid-go) 版本。

更多信息：[API 文档](https://docs.rs/snowid)、[示例](https://github.com/rixlhq/snowid-rust/tree/main/examples)、[更新日志](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md)和[变异测试](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md)。

基于 [MIT 许可证](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE)发布。

本文档是翻译版本，最新内容请以[英文 README](../../README.md) 为准。
