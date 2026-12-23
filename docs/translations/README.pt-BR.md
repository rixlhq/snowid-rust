<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="Logo do SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID para Rust</h1>
  <p>Um gerador de IDs Snowflake lock-free.<br>IDs de 64 bits ordenados por tempo, únicos em até 1.024 nós por padrão.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://crates.io/crates/snowid"><img alt="crates.io version" src="https://img.shields.io/crates/v/snowid?style=for-the-badge&label=crates.io&labelColor=000000&color=336791" height="28"></a>
<a href="https://docs.rs/snowid"><img alt="API documentation" src="https://img.shields.io/docsrs/snowid?style=for-the-badge&label=docs.rs&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-rust/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>Português</b> ·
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

## Início rápido

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

O `1` é o ID do nó. Dê a cada gerador que roda ao mesmo tempo seu próprio número, porque dois geradores com o mesmo ID de nó podem produzir os mesmos IDs.

## O que há em um ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="O u64 151819733950271234 se divide em um timestamp de 42 bits, um ID de nó de 10 bits e uma sequência de 12 bits. Em Base62, o mesmo ID é BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

O timestamp vem primeiro, então os IDs ficam ordenados pelo momento da criação. Você pode extrair cada uma das partes:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Os timestamps contam a partir de 2024-01-01 UTC e vão até 2163. Se você armazenar os IDs em uma coluna de 64 bits com sinal, como o `bigint` do PostgreSQL, eles cabem nela até 2093.

## Como compartilhar um gerador

Um gerador é thread-safe e não precisa de lock. Coloque-o em um `static` ou em um `Arc`:

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

Os IDs de um mesmo gerador são sempre crescentes.

## Base62

O Base62 converte um ID em uma string curta de letras e dígitos para URLs e APIs. Também evita que o JavaScript arredonde números grandes.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

As strings têm 10 caracteres hoje e passam a ter 11 em 2030. Para evitar a alocação no heap, use `generate_base62_array` ou `generate_base62_into`.

## Lotes

Preencha um buffer em uma única chamada quando precisar de muitos IDs:

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Quando os IDs de um milissegundo acabam

Por padrão, um gerador tem 4.096 IDs disponíveis a cada milissegundo. Depois disso, `generate` e `generate_batch` avançam para o próximo milissegundo sem esperar. Os IDs continuam exclusivos e em ordem, mas sob carga contínua seus timestamps podem ficar à frente do relógio.

Se isso não for aceitável, use os métodos `try`. Eles nunca se adiantam:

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

## Configuração

O nó e a sequência dividem 22 bits. Mais bits para o nó significam menos IDs por milissegundo:

| Bits de nó | Nós | IDs por milissegundo, por nó |
| --- | --- | --- |
| 6 | 64 | 65.536 |
| 8 | 256 | 16.384 |
| **10 (padrão)** | 1.024 | 4.096 |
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

Use a mesma configuração em todos os lugares. IDs criados com epoch ou tamanho de nó diferentes não podem ser comparados nem decodificados corretamente.

## Desempenho

| Método | Tempo |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1.024 IDs | 430 ns |

<sub>Versão 3.1.0 em um Apple M3 Pro, uma thread.</sub>

Threads que compartilham um gerador competem por ele. Com 8 threads gerando 1.024 IDs cada uma, um único gerador compartilhado levou 446 µs, e um gerador por thread levou 109 µs. Se você precisa dessa velocidade, dê a cada thread seu próprio gerador e ID de nó.

Rode os benchmarks no seu próprio hardware com `cargo bench`.

## Projetos relacionados

O SnowID é desenvolvido pela [Rixl](https://rixl.com), infraestrutura de mídia para vídeo, imagens e feeds. O mesmo formato de ID está disponível para [PostgreSQL](https://github.com/rixlhq/snowid-postgres) e [Go](https://github.com/rixlhq/snowid-go).

Mais: [documentação da API](https://docs.rs/snowid), [exemplos](https://github.com/rixlhq/snowid-rust/tree/main/examples), [changelog](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) e [testes de mutação](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Publicado sob a [Licença MIT](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Esta é uma tradução; o [README em inglês](../../README.md) é a versão mais atualizada.
