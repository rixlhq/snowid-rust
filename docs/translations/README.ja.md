<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID ロゴ" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>Rust 用 SnowID</h1>
  <p>ロックフリーの Snowflake ID ジェネレーター。<br>時刻順にソートされる 64 ビット ID。デフォルトで最大 1,024 ノード間で一意です。</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <b>日本語</b> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## クイックスタート

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

`1` はノード ID です。同じノード ID を持つ 2 つのジェネレーターは同じ ID を生成する可能性があるため、同時に稼働するジェネレーターにはそれぞれ異なる番号を割り当ててください。

## ID の構造

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="u64 の 151819733950271234 は、42 ビットのタイムスタンプ、10 ビットのノード ID、12 ビットのシーケンスに分解されます。同じ ID を Base62 で表すと BDKpYLONVK です。" src="../../assets/snowid-layout-light.svg" width="720">
</picture>

タイムスタンプが先頭に来るため、ID は作成時刻の順にソートされます。各部分は ID から取り出せます。

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

タイムスタンプは 2024-01-01 UTC を起点とし、2163 年まで使えます。PostgreSQL の `bigint` のような符号付き 64 ビットの列に ID を格納する場合は、2093 年まで収まります。

## ジェネレーターの共有

ジェネレーターはスレッドセーフで、ロックは不要です。`static` または `Arc` に入れて使います。

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

1 つのジェネレーターから生成される ID は常に増加します。

## Base62

Base62 は、ID を URL や API 向けの短い英数字の文字列に変換します。JavaScript で大きな数値が丸められる問題も避けられます。

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

文字列の長さは現時点では 10 文字ですが、2030 年に 11 文字になります。ヒープアロケーションを避けるには、`generate_base62_array` または `generate_base62_into` を使います。

## バッチ生成

大量の ID が必要な場合は、1 回の呼び出しでバッファーをまとめて埋められます。

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## 1 ミリ秒の上限に達したとき

デフォルトでは、1 つのジェネレーターが発行できる ID は 1 ミリ秒あたり 4,096 個です。それを超えると、`generate` と `generate_batch` は待たずに次のミリ秒へ進みます。ID の一意性と順序は保たれますが、高負荷が続くと、タイムスタンプが現在時刻より先に進むことがあります。

それが許容できない場合は、`try` 系のメソッドを使ってください。こちらは現在時刻より先に進むことはありません。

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

## 設定

ノードとシーケンスで 22 ビットを分け合います。ノードのビット数を増やすと、1 ミリ秒あたりの ID 数は減ります。

| ノードビット数 | ノード数 | ID 数（1 ノード・1 ミリ秒あたり） |
| --- | --- | --- |
| 6 | 64 | 65,536 |
| 8 | 256 | 16,384 |
| **10 (デフォルト)** | 1,024 | 4,096 |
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

どこでも同じ設定を使ってください。エポックやノードのビット数が異なる設定で生成した ID は、正しく比較することもデコードすることもできません。

## パフォーマンス

| メソッド | 所要時間 |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`、1,024 個の ID | 430 ns |

<sub>バージョン 3.1.0、Apple M3 Pro、1 スレッドで計測。</sub>

ジェネレーターを複数のスレッドで共有すると、競合が発生します。8 スレッドがそれぞれ 1,024 個の ID を生成した場合、共有ジェネレーター 1 つでは 446 µs、スレッドごとのジェネレーターでは 109 µs かかりました。その速度が必要なら、スレッドごとに専用のジェネレーターとノード ID を割り当ててください。

`cargo bench` を実行すれば、手元のハードウェアでベンチマークを取れます。

## 関連プロジェクト

SnowID は、動画・画像・フィード向けのメディアインフラを手がける [Rixl](https://rixl.com) が開発しています。同じ ID 形式は [PostgreSQL](https://github.com/rixlhq/snowid-postgres) と [Go](https://github.com/rixlhq/snowid-go) でも利用できます。

その他: [API ドキュメント](https://docs.rs/snowid)、[サンプル](https://github.com/rixlhq/snowid-rust/tree/main/examples)、[変更履歴](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md)、[ミューテーションテスト](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md)。

[MIT License](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE) のもとで公開されています。

この README は翻訳版であり、最新版は [English README](../../README.md) です。
