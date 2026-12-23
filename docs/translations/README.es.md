<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="Logotipo de SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID para Rust</h1>
  <p>Un generador de IDs Snowflake sin bloqueos.<br>IDs de 64 bits ordenados por tiempo, únicos en hasta 1.024 nodos por defecto.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <b>Español</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Inicio rápido

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

El `1` es el ID de nodo. Asigna un número distinto a cada generador que se ejecute al mismo tiempo, porque dos generadores con el mismo ID de nodo pueden producir los mismos IDs.

## Qué contiene un ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="El u64 151819733950271234 se divide en una marca de tiempo de 42 bits, un ID de nodo de 10 bits y una secuencia de 12 bits. En Base62, el mismo ID es BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

La marca de tiempo va primero, así que los IDs se ordenan por fecha de creación. Puedes recuperar cada una de sus partes:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Las marcas de tiempo cuentan desde el 2024-01-01 UTC y llegan hasta el año 2163. Si almacenas IDs en una columna de 64 bits con signo, como el `bigint` de PostgreSQL, caben hasta el año 2093.

## Compartir un generador

Un generador es thread-safe y no necesita bloqueos. Guárdalo en un `static` o en un `Arc`:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

Los IDs de un mismo generador siempre aumentan.

## Base62

Base62 convierte un ID en una cadena corta de letras y dígitos para URLs y APIs. También evita que JavaScript redondee los números grandes.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Actualmente las cadenas tienen 10 caracteres y en 2030 pasarán a tener 11. Para evitar la asignación en el heap, usa `generate_base62_array` o `generate_base62_into`.

## Lotes

Llena un buffer en una sola llamada cuando necesites muchos IDs:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Cuando un milisegundo se llena

Por defecto, un generador dispone de 4.096 IDs por cada milisegundo. Pasado ese límite, `generate` y `generate_batch` pasan al milisegundo siguiente sin esperar. Los IDs se mantienen únicos y en orden, pero bajo carga sostenida sus marcas de tiempo pueden adelantarse al reloj.

Si eso no es aceptable, usa los métodos `try`. Nunca se adelantan:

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

## Configuración

El nodo y la secuencia comparten 22 bits. Más bits para nodos implican menos IDs por milisegundo:

| Bits de nodo | Nodos | IDs por milisegundo, por nodo |
| --- | --- | --- |
| 6 | 64 | 65.536 |
| 8 | 256 | 16.384 |
| **10 (por defecto)** | 1.024 | 4.096 |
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

Usa la misma configuración en todas partes. Los IDs creados con un epoch o un tamaño de nodo distintos no se pueden comparar ni decodificar correctamente.

## Rendimiento

| Método | Tiempo |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1.024 IDs | 430 ns |

<sub>Versión 3.1.0 en un Apple M3 Pro, un hilo.</sub>

Los hilos que comparten un generador compiten por él. Con 8 hilos generando 1.024 IDs cada uno, un generador compartido tardó 446 µs, y un generador por hilo, 109 µs. Si necesitas esa velocidad, asigna a cada hilo su propio generador y su propio ID de nodo.

Ejecuta los benchmarks en tu propio hardware con `cargo bench`.

## Proyectos relacionados

SnowID está desarrollado por [Rixl](https://rixl.com), infraestructura multimedia para video, imágenes y feeds. El mismo formato de ID está disponible para [PostgreSQL](https://github.com/rixlhq/snowid-postgres) y [Go](https://github.com/rixlhq/snowid-go).

Más información: [documentación de la API](https://docs.rs/snowid), [ejemplos](https://github.com/rixlhq/snowid-rust/tree/main/examples), [registro de cambios](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) y [pruebas de mutación](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Publicado bajo la [licencia MIT](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Este documento es una traducción y el [README en inglés](../../README.md) es la versión más actualizada.
