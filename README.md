<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID logo" src="assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID for Rust</h1>
  <p>A lock-free Snowflake ID generator.<br>Time-sorted 64-bit IDs, unique across up to 1,024 nodes by default.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <b>English</b> ·
  <a href="docs/translations/README.zh-CN.md">简体中文</a> ·
  <a href="docs/translations/README.pt-BR.md">Português</a> ·
  <a href="docs/translations/README.es.md">Español</a> ·
  <a href="docs/translations/README.ja.md">日本語</a> ·
  <a href="docs/translations/README.ko.md">한국어</a> ·
  <a href="docs/translations/README.ru.md">Русский</a> ·
  <a href="docs/translations/README.tr.md">Türkçe</a> ·
  <a href="docs/translations/README.fr.md">Français</a> ·
  <a href="docs/translations/README.de.md">Deutsch</a> ·
  <a href="docs/translations/README.id.md">Indonesia</a>
</p>

</div>

## Quick start

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

The `1` is the node ID. Give every generator that runs at the same time its own number, because two generators with the same node ID can produce the same IDs.

## What's in an ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="The u64 151819733950271234 splits into a 42-bit timestamp, a 10-bit node ID and a 12-bit sequence. In Base62 the same ID is BDKpYLONVK." src="assets/snowid-layout-light.svg" width="720">
</picture>

The timestamp comes first, so IDs sort by creation time. You can read each part back:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Timestamps count from 2024-01-01 UTC and last until 2163. If you store IDs in a signed 64-bit column such as PostgreSQL's `bigint`, they fit until 2093.

## Sharing a generator

A generator is thread-safe and needs no lock. Put it in a `static` or an `Arc`:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

IDs from one generator always increase.

## Base62

Base62 turns an ID into a short string of letters and digits for URLs and APIs. It also avoids JavaScript rounding large numbers.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Strings are 10 characters long today and grow to 11 in 2030. To skip the heap allocation, use `generate_base62_array` or `generate_base62_into`.

## Batches

Fill a buffer in one call when you need many IDs:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## When a millisecond is full

By default, a generator has 4,096 IDs for each millisecond. After that, `generate` and `generate_batch` move on to the next millisecond without waiting. IDs stay unique and in order, but under sustained load their timestamps can run ahead of the clock.

If that isn't acceptable, use the `try` methods. They never run ahead:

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

## Configuration

Node and sequence share 22 bits. More bits for nodes means fewer IDs per millisecond:

| Node bits | Nodes | IDs per millisecond, per node |
| --- | --- | --- |
| 6 | 64 | 65,536 |
| 8 | 256 | 16,384 |
| **10 (default)** | 1,024 | 4,096 |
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

Use the same configuration everywhere. IDs made with a different epoch or node size can't be compared or decoded correctly.

## Performance

| Method | Time |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1,024 IDs | 430 ns |

<sub>Version 3.1.0 on an Apple M3 Pro, one thread.</sub>

Threads sharing a generator compete for it. With 8 threads making 1,024 IDs each, one shared generator took 446 µs, and a generator per thread took 109 µs. If you need that speed, give each thread its own generator and node ID.

Run the benchmarks on your own hardware with `cargo bench`.

## Related projects

SnowID is built by [Rixl](https://rixl.com), media infrastructure for video, images and feeds. The same ID format is available for [PostgreSQL](https://github.com/rixlhq/snowid-postgres) and [Go](https://github.com/rixlhq/snowid-go).

More: [API documentation](https://docs.rs/snowid), [examples](https://github.com/rixlhq/snowid-rust/tree/main/examples), [changelog](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) and [mutation testing](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Released under the [MIT License](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).
