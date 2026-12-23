<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID-Logo" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID für Rust</h1>
  <p>Ein lock-freier Snowflake-ID-Generator.<br>Zeitsortierte 64-Bit-IDs, standardmäßig eindeutig über bis zu 1.024 Knoten hinweg.</p>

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
  <b>Deutsch</b> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Schnellstart

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

Die `1` ist die Knoten-ID. Gib jedem Generator, der gleichzeitig läuft, eine eigene Nummer, denn zwei Generatoren mit derselben Knoten-ID können dieselben IDs erzeugen.

## Was eine ID enthält

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="Der u64 151819733950271234 besteht aus einem 42-Bit-Zeitstempel, einer 10-Bit-Knoten-ID und einer 12-Bit-Sequenz. In Base62 ist dieselbe ID BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Der Zeitstempel steht vorne, sodass sich IDs nach Erstellungszeitpunkt sortieren. Du kannst jeden Teil wieder auslesen:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Zeitstempel zählen ab 2024-01-01 UTC und reichen bis 2163. Wenn du IDs in einer vorzeichenbehafteten 64-Bit-Spalte wie `bigint` in PostgreSQL speicherst, passen sie bis 2093 hinein.

## Einen Generator gemeinsam nutzen

Ein Generator ist threadsicher und kommt ohne Locks aus. Lege ihn in einem `static` oder einem `Arc` ab:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

IDs eines einzelnen Generators steigen immer an.

## Base62

Base62 wandelt eine ID für URLs und APIs in einen kurzen String aus Buchstaben und Ziffern um. Außerdem verhindert es, dass JavaScript große Zahlen rundet.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Die Strings sind heute 10 Zeichen lang, 2030 wachsen sie auf 11. Um die Heap-Allokation zu vermeiden, verwende `generate_base62_array` oder `generate_base62_into`.

## Batches

Fülle einen Puffer mit einem einzigen Aufruf, wenn du viele IDs brauchst:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Wenn eine Millisekunde voll ist

Standardmäßig stehen einem Generator pro Millisekunde 4.096 IDs zur Verfügung. Sind sie aufgebraucht, wechseln `generate` und `generate_batch` ohne zu warten zur nächsten Millisekunde. Die IDs bleiben eindeutig und sortiert, aber unter anhaltender Last können ihre Zeitstempel der Uhr vorauseilen.

Wenn das nicht akzeptabel ist, verwende die `try`-Methoden. Damit eilen Zeitstempel nie voraus:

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

## Konfiguration

Knoten und Sequenz teilen sich 22 Bit. Mehr Bits für Knoten bedeuten weniger IDs pro Millisekunde:

| Knoten-Bits | Knoten | IDs pro Millisekunde und Knoten |
| --- | --- | --- |
| 6 | 64 | 65.536 |
| 8 | 256 | 16.384 |
| **10 (Standard)** | 1.024 | 4.096 |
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

Verwende überall dieselbe Konfiguration. IDs, die mit einer anderen Epoche oder Anzahl von Knoten-Bits erzeugt wurden, lassen sich nicht korrekt vergleichen oder dekodieren.

## Performance

| Methode | Zeit |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1.024 IDs | 430 ns |

<sub>Version 3.1.0 auf einem Apple M3 Pro, ein Thread.</sub>

Threads, die sich einen Generator teilen, konkurrieren um ihn. Bei 8 Threads, die jeweils 1.024 IDs erzeugen, brauchte ein gemeinsam genutzter Generator 446 µs; mit einem Generator pro Thread waren es 109 µs. Wenn du diese Geschwindigkeit brauchst, gib jedem Thread einen eigenen Generator und eine eigene Knoten-ID.

Führe die Benchmarks mit `cargo bench` auf deiner eigenen Hardware aus.

## Verwandte Projekte

SnowID wird von [Rixl](https://rixl.com) entwickelt, einer Medieninfrastruktur für Videos, Bilder und Feeds. Dasselbe ID-Format gibt es auch für [PostgreSQL](https://github.com/rixlhq/snowid-postgres) und [Go](https://github.com/rixlhq/snowid-go).

Mehr: [API-Dokumentation](https://docs.rs/snowid), [Beispiele](https://github.com/rixlhq/snowid-rust/tree/main/examples), [Changelog](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) und [Mutationstests](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Veröffentlicht unter der [MIT-Lizenz](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Dies ist eine Übersetzung; die [englische README](../../README.md) ist die aktuellste Version.
