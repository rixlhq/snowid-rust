<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID logosu" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>Rust için SnowID</h1>
  <p>Lock-free bir Snowflake ID üreteci.<br>Zamana göre sıralı 64 bit ID'ler, varsayılan olarak 1.024 node'a kadar benzersiz.</p>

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
  <a href="README.ru.md">Русский</a> ·
  <b>Türkçe</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Hızlı başlangıç

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

Buradaki `1`, node ID'sidir. Aynı anda çalışan her üretece kendi numarasını verin, çünkü aynı node ID'sine sahip iki üreteç aynı ID'leri üretebilir.

## Bir ID'nin içinde ne var

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="151819733950271234 değerindeki u64; 42 bitlik zaman damgası, 10 bitlik node ID'si ve 12 bitlik sıra numarasına ayrılır. Aynı ID'nin Base62 karşılığı BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Zaman damgası en başta gelir, böylece ID'ler oluşturulma zamanına göre sıralanır. Her bir parçayı ID'den geri okuyabilirsiniz:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Zaman damgaları 2024-01-01 UTC'den itibaren sayılır ve 2163'e kadar yeter. ID'leri PostgreSQL'deki `bigint` gibi 64 bitlik işaretli bir sütunda saklıyorsanız 2093'e kadar sığarlar.

## Üreteci paylaşma

Üreteç thread-safe'tir ve kilit gerektirmez. Onu bir `static` veya `Arc` içinde tutun:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

Aynı üreteçten çıkan ID'ler her zaman artar.

## Base62

Base62, URL'ler ve API'ler için bir ID'yi kısa bir harf ve rakam dizisine dönüştürür. Ayrıca JavaScript'in büyük sayıları yuvarlamasını önler.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Dizeler bugün 10 karakterdir, 2030'da 11 karaktere çıkar. Heap allocation'dan kaçınmak için `generate_base62_array` veya `generate_base62_into` kullanın.

## Toplu üretim

Çok sayıda ID'ye ihtiyacınız olduğunda bir tamponu tek çağrıda doldurun:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Milisaniye dolduğunda

Varsayılan olarak bir üreteç her milisaniyede 4.096 ID üretebilir. Bu sınır aşıldığında `generate` ve `generate_batch` beklemeden sonraki milisaniyeye geçer. ID'ler benzersiz ve sıralı kalır, ancak sürekli yük altında zaman damgaları saatin önüne geçebilir.

Bu sizin için kabul edilemezse `try` yöntemlerini kullanın. Bunlar saatin asla önüne geçmez:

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

## Yapılandırma

Node ve sıra numarası 22 biti paylaşır. Node'lara daha fazla bit ayırmak, milisaniye başına daha az ID demektir:

| Node bit sayısı | Node sayısı | Node başına milisaniyede ID |
| --- | --- | --- |
| 6 | 64 | 65.536 |
| 8 | 256 | 16.384 |
| **10 (varsayılan)** | 1.024 | 4.096 |
| 12 | 4.096 | 1.024 |
| 16 | 65.536 | 64 |

```rust
use snowid::{SnowID, SnowIDConfig};

let config = SnowIDConfig::builder()
    .node_bits(8)
    .unwrap()
    .epoch(1_577_836_800_000) // 2020-01-01 UTC, in Unix milliseconds
    .build();

let generator = SnowID::with_config(1, config).unwrap();
```

Her yerde aynı yapılandırmayı kullanın. Farklı bir epoch veya node boyutuyla üretilen ID'ler doğru şekilde karşılaştırılamaz veya çözülemez.

## Performans

| Yöntem | Süre |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1.024 ID | 430 ns |

<sub>Sürüm 3.1.0, Apple M3 Pro üzerinde, tek thread.</sub>

Aynı üreteci paylaşan thread'ler onu kullanmak için birbiriyle yarışır. Her biri 1.024 ID üreten 8 thread ile süre, paylaşılan tek üreteçte 446 µs, her thread'e ayrı üreteçte ise 109 µs oldu. Bu hıza ihtiyacınız varsa her thread'e kendi üretecini ve node ID'sini verin.

Benchmark'ları `cargo bench` ile kendi donanımınızda çalıştırın.

## İlgili projeler

SnowID; video, görsel ve içerik akışları için medya altyapısı sağlayan [Rixl](https://rixl.com) tarafından geliştirilmiştir. Aynı ID biçimi [PostgreSQL](https://github.com/rixlhq/snowid-postgres) ve [Go](https://github.com/rixlhq/snowid-go) için de mevcuttur.

Daha fazlası: [API dokümantasyonu](https://docs.rs/snowid), [örnekler](https://github.com/rixlhq/snowid-rust/tree/main/examples), [değişiklik günlüğü](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) ve [mutasyon testi](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

[MIT Lisansı](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE) altında yayımlanmıştır.

Bu belge bir çeviridir; en güncel sürüm [İngilizce README](../../README.md) dosyasıdır.
