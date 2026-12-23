<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="Logo SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID pour Rust</h1>
  <p>Un générateur d'ID Snowflake sans verrou.<br>ID 64 bits triés chronologiquement, uniques sur un maximum de 1 024 nœuds par défaut.</p>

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
  <b>Français</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Démarrage rapide

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

Le `1` est l'ID de nœud. Attribuez un numéro différent à chacun des générateurs actifs en même temps, car deux générateurs ayant le même ID de nœud peuvent produire les mêmes ID.

## Ce que contient un ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="Le u64 151819733950271234 se décompose en un horodatage de 42 bits, un ID de nœud de 10 bits et une séquence de 12 bits. En Base62, le même ID est BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

L'horodatage vient en premier : les ID se trient donc par date de création. Vous pouvez extraire chacune des parties :

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

Les horodatages sont comptés à partir du 1er janvier 2024 (UTC) et restent valables jusqu'en 2163. Si vous stockez des ID dans une colonne signée de 64 bits comme le `bigint` de PostgreSQL, ils y tiennent jusqu'en 2093.

## Partager un générateur

Un générateur est thread-safe et n'a besoin d'aucun verrou. Placez-le dans un `static` ou un `Arc` :

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

Les ID d'un même générateur sont toujours croissants.

## Base62

L'encodage Base62 transforme un ID en une courte chaîne de lettres et de chiffres pour les URL et les API. Il évite aussi les arrondis que JavaScript applique aux grands nombres.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

Les chaînes font 10 caractères aujourd'hui et passeront à 11 en 2030. Pour éviter l'allocation sur le tas, utilisez `generate_base62_array` ou `generate_base62_into`.

## Lots

Remplissez un tampon en un seul appel lorsque vous avez besoin de nombreux ID :

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## Quand une milliseconde est saturée

Par défaut, un générateur dispose de 4 096 ID par milliseconde. Au-delà, `generate` et `generate_batch` passent à la milliseconde suivante sans attendre. Les ID restent uniques et ordonnés, mais sous une charge soutenue, leurs horodatages peuvent prendre de l'avance sur l'horloge.

Si ce n'est pas acceptable, utilisez les méthodes `try`. Elles ne prennent jamais d'avance :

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

Le nœud et la séquence partagent 22 bits. Plus il y a de bits pour les nœuds, moins il y a d'ID par milliseconde :

| Bits de nœud | Nœuds | ID par milliseconde, par nœud |
| --- | --- | --- |
| 6 | 64 | 65 536 |
| 8 | 256 | 16 384 |
| **10 (par défaut)** | 1 024 | 4 096 |
| 12 | 4 096 | 1 024 |
| 16 | 65 536 | 64 |

```rust
use snowid::{SnowID, SnowIDConfig};

let config = SnowIDConfig::builder()
    .node_bits(8)
    .unwrap()
    .epoch(1_577_836_800_000) // 2020-01-01 UTC, in Unix milliseconds
    .build();

let generator = SnowID::with_config(1, config).unwrap();
```

Utilisez la même configuration partout. Les ID créés avec une époque ou une taille de nœud différente ne peuvent pas être comparés ni décodés correctement.

## Performances

| Méthode | Temps |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, 1 024 ID | 430 ns |

<sub>Version 3.1.0 sur un Apple M3 Pro, un seul thread.</sub>

Des threads qui partagent un générateur entrent en concurrence pour y accéder. Pour 8 threads produisant chacun 1 024 ID, il a fallu 446 µs avec un générateur partagé et 109 µs avec un générateur par thread. Si vous avez besoin de cette vitesse, donnez à chaque thread son propre générateur et son propre ID de nœud.

Lancez les benchmarks sur votre propre matériel avec `cargo bench`.

## Projets associés

SnowID est développé par [Rixl](https://rixl.com), une infrastructure média pour la vidéo, les images et les flux. Le même format d'ID est disponible pour [PostgreSQL](https://github.com/rixlhq/snowid-postgres) et [Go](https://github.com/rixlhq/snowid-go).

Voir aussi : [documentation de l'API](https://docs.rs/snowid), [exemples](https://github.com/rixlhq/snowid-rust/tree/main/examples), [journal des modifications](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md) et [tests de mutation](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

Publié sous la [licence MIT](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE).

Ce document est une traduction ; le [README en anglais](../../README.md) est la version la plus à jour.
