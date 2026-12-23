<div align="center">
  <a href="https://github.com/rixlhq/snowid-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID 로고" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>Rust용 SnowID</h1>
  <p>락 프리(lock-free) Snowflake ID 생성기.<br>시간순으로 정렬되며 기본 설정에서 최대 1,024개 노드에 걸쳐 고유한 64비트 ID.</p>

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
  <b>한국어</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## 빠른 시작

```bash
cargo add snowid
```

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();
```

`1`은 노드 ID입니다. 동시에 실행되는 생성기에는 각각 다른 번호를 지정하세요. 노드 ID가 같은 두 생성기는 동일한 ID를 생성할 수 있기 때문입니다.

## ID의 구성

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-rust/main/assets/snowid-layout-dark.svg">
  <img alt="u64 151819733950271234가 42비트 타임스탬프, 10비트 노드 ID, 12비트 시퀀스로 나뉩니다. Base62로 표현하면 같은 ID는 BDKpYLONVK입니다." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

타임스탬프가 맨 앞에 오므로 ID는 생성 시간순으로 정렬됩니다. 각 부분을 다시 추출할 수 있습니다.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();
let id = generator.generate();

let (timestamp, node, sequence) = generator.extract.decompose(id);
let unix_ms = timestamp + generator.config.epoch();
```

타임스탬프는 2024-01-01 UTC부터 계산되며 2163년까지 사용할 수 있습니다. PostgreSQL의 `bigint` 같은 부호 있는 64비트 컬럼에 ID를 저장하는 경우에는 2093년까지 컬럼 범위에 들어갑니다.

## 생성기 공유

생성기는 스레드에 안전하며 락이 필요 없습니다. `static`이나 `Arc`에 넣어 사용하세요.

```rust
use snowid::SnowID;
use std::sync::LazyLock;

static IDS: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(1).unwrap());

let id = IDS.generate();
```

한 생성기가 만든 ID는 항상 증가합니다.

## Base62

Base62는 ID를 URL과 API에 쓸 수 있는, 영문자와 숫자로 된 짧은 문자열로 변환합니다. JavaScript가 큰 숫자를 반올림하는 문제도 피할 수 있습니다.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let text = generator.generate_base62();
let id = generator.decode_base62(&text).unwrap();
```

문자열은 현재 10자이며 2030년에는 11자로 늘어납니다. 힙 할당을 피하려면 `generate_base62_array` 또는 `generate_base62_into`를 사용하세요.

## 배치

ID가 많이 필요하면 한 번의 호출로 버퍼를 채우세요.

```rust
use snowid::SnowID;

let generator = SnowID::new(1).unwrap();

let mut ids = [0u64; 1024];
generator.generate_batch(&mut ids);
```

## 밀리초당 ID가 소진되면

기본적으로 생성기는 밀리초마다 4,096개의 ID를 쓸 수 있습니다. 이를 모두 쓰면 `generate`와 `generate_batch`는 기다리지 않고 다음 밀리초로 넘어갑니다. ID의 고유성과 순서는 유지되지만, 부하가 계속되면 타임스탬프가 시계보다 앞서 나갈 수 있습니다.

이를 허용할 수 없다면 `try` 메서드를 사용하세요. 이 메서드들은 절대 시계보다 앞서 나가지 않습니다.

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

## 설정

노드와 시퀀스는 22비트를 나눠 씁니다. 노드에 비트를 더 많이 할당할수록 밀리초당 ID 수는 줄어듭니다.

| 노드 비트 | 노드 수 | 노드별 밀리초당 ID 수 |
| --- | --- | --- |
| 6 | 64 | 65,536 |
| 8 | 256 | 16,384 |
| **10 (기본값)** | 1,024 | 4,096 |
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

모든 곳에서 같은 설정을 사용하세요. epoch 값이나 노드 크기가 다른 설정으로 만든 ID는 올바르게 비교하거나 디코딩할 수 없습니다.

## 성능

| 메서드 | 소요 시간 |
| --- | --- |
| `generate` | 22 ns |
| `generate_base62_array` | 25 ns |
| `generate_base62` | 42 ns |
| `generate_batch`, ID 1,024개 | 430 ns |

<sub>버전 3.1.0, Apple M3 Pro, 단일 스레드 기준.</sub>

여러 스레드가 생성기 하나를 공유하면 경합이 발생합니다. 스레드 8개가 각각 ID 1,024개를 생성할 때, 생성기 하나를 공유하면 446 µs, 스레드마다 생성기를 두면 109 µs가 걸렸습니다. 그 정도 속도가 필요하다면 스레드마다 별도의 생성기와 노드 ID를 지정하세요.

사용 중인 하드웨어에서 `cargo bench`로 벤치마크를 직접 실행해 보세요.

## 관련 프로젝트

SnowID는 [Rixl](https://rixl.com)에서 만들었습니다. Rixl은 영상, 이미지, 피드를 위한 미디어 인프라입니다. 같은 ID 형식을 [PostgreSQL](https://github.com/rixlhq/snowid-postgres)과 [Go](https://github.com/rixlhq/snowid-go)에서도 사용할 수 있습니다.

더 보기: [API 문서](https://docs.rs/snowid), [예제](https://github.com/rixlhq/snowid-rust/tree/main/examples), [변경 이력](https://github.com/rixlhq/snowid-rust/blob/main/CHANGELOG.md), [뮤테이션 테스트](https://github.com/rixlhq/snowid-rust/blob/main/MUTATION_TESTING.md).

[MIT 라이선스](https://github.com/rixlhq/snowid-rust/blob/main/LICENSE)에 따라 배포됩니다.

이 문서는 번역본이며, 가장 최신 버전은 [English README](../../README.md)입니다.
