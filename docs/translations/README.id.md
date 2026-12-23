<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="Logo SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID untuk Rust</h1>
  <p>Generator ID Snowflake yang lock-free.<br>ID 64-bit yang terurut berdasarkan waktu, unik lintas node hingga 1.024 node secara default.</p>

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
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Indonesia</b>
</p>

</div>

## Mulai cepat

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

Angka `1` adalah ID node. Beri nomor tersendiri untuk setiap generator yang berjalan bersamaan, karena dua generator dengan ID node yang sama dapat menghasilkan ID yang sama.

## Isi sebuah ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="Nilai u64 151819733950271234 terbagi menjadi timestamp 42-bit, ID node 10-bit, dan sequence 12-bit. Dalam Base62, ID yang sama adalah BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Timestamp berada di depan, sehingga ID terurut berdasarkan waktu pembuatannya. Anda dapat membaca kembali setiap bagiannya:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Timestamp dihitung dari 2024-01-01 UTC dan cukup hingga tahun 2163. Jika Anda menyimpan ID di kolom 64-bit signed seperti `bigint` di PostgreSQL, ID masih muat hingga tahun 2093.

## Berbagi generator

Generator bersifat thread-safe dan tidak memerlukan lock. Simpan di `static` atau `Arc`:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

Nilai ID dari satu generator selalu naik.

## Base62

Base62 mengubah ID menjadi string pendek berisi huruf dan angka untuk URL dan API. Ini juga mencegah JavaScript membulatkan angka yang besar.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Saat ini panjang string 10 karakter dan akan menjadi 11 karakter pada tahun 2030. Untuk menghindari alokasi heap, gunakan `generate_base62_array` atau `generate_base62_into`.

## Batch

Isi buffer dalam satu panggilan jika Anda membutuhkan banyak ID:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Saat jatah satu milidetik habis

Secara default, sebuah generator memiliki 4.096 ID untuk setiap milidetik. Setelah itu, `generate` dan `generate_batch` beralih ke milidetik berikutnya tanpa menunggu. ID tetap unik dan berurutan, tetapi jika beban tinggi berlangsung terus-menerus, timestamp-nya dapat mendahului jam.

Jika itu tidak dapat diterima, gunakan metode `try`. Metode ini tidak pernah mendahului:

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

## Konfigurasi

Node dan sequence berbagi 22 bit. Makin banyak bit untuk node, makin sedikit ID per milidetik:

| Bit node | Node | ID per milidetik, per node |
| --- | --- | --- |
| 6 | 64 | 65.536 |
| 8 | 256 | 16.384 |
| **10 (default)** | 1.024 | 4.096 |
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

Gunakan konfigurasi yang sama di semua tempat. ID yang dibuat dengan epoch atau ukuran node yang berbeda tidak dapat dibandingkan atau di-decode dengan benar.

## Performa

| Metode | Waktu |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1.024 ID | 430 ns |

<sub>Versi 3.1.0 pada Apple M3 Pro, satu thread.</sub>

Thread yang berbagi satu generator akan saling berebut. Dengan 8 thread yang masing-masing membuat 1.024 ID, satu generator bersama memerlukan 446 µs, sedangkan satu generator per thread memerlukan 109 µs. Jika Anda membutuhkan kecepatan itu, beri setiap thread generator dan ID node-nya sendiri.

Jalankan benchmark di perangkat keras Anda sendiri dengan `cargo bench`.

## Proyek terkait

SnowID dibuat oleh [Rixl](https://rixl.com), infrastruktur media untuk video, gambar, dan feed. Format ID yang sama tersedia untuk [PostgreSQL](https://github.com/rixlhq/snowid-postgres) dan [Go](https://github.com/rixlhq/snowid-go).

Selengkapnya: [dokumentasi API](https://docs.rs/snowid), [contoh](https://github.com/rixlhq/snowid-rust/tree/main/examples), [changelog](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md), dan [mutation testing](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Dirilis dengan [Lisensi MIT](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Dokumen ini adalah terjemahan; versi yang paling mutakhir adalah [README bahasa Inggris](../../README.md).
