# Changelog

## [3.1.2](https://github.com/rixlhq/snowid-rust/compare/v3.1.1...v3.1.2) (2027-01-01)


### Bug Fixes

* **test:** make test_recent_epoch relative to current time ([77e1ee4](https://github.com/rixlhq/snowid-rust/commit/77e1ee47e2edb07b76a55c08913bef390ffc3f39))

## [3.1.1](https://github.com/rixlhq/snowid-rust/compare/v3.1.0...v3.1.1) (2026-12-23)


### Bug Fixes

* **docs:** rework README and fix examples for Rust 2024 ([893af15](https://github.com/rixlhq/snowid-rust/commit/893af15cdaf4edc4d25ef0c6a320382f352f472a))
* **readme:** add Brazilian Portuguese translation ([cbae1bf](https://github.com/rixlhq/snowid-rust/commit/cbae1bfcee51714451baf970ac697f36d0f1785a))
* **readme:** add French translation ([fa8211e](https://github.com/rixlhq/snowid-rust/commit/fa8211ec34ceeaf430cd58506191434555515dc3))
* **readme:** add German translation ([3231c7a](https://github.com/rixlhq/snowid-rust/commit/3231c7a030cd2618205ce315bbecd43079ddafb6))
* **readme:** add Indonesian translation ([a083f04](https://github.com/rixlhq/snowid-rust/commit/a083f044b6bc9f12b49f5571df8eed71e67097b5))
* **readme:** add Japanese translation ([d37eba1](https://github.com/rixlhq/snowid-rust/commit/d37eba1129e3985d35a78dd94c4ce8e107cf058a))
* **readme:** add Korean translation ([76dde3a](https://github.com/rixlhq/snowid-rust/commit/76dde3aa994b32f5cd30dcc741a229140cb278f6))
* **readme:** add Russian translation ([16fc65a](https://github.com/rixlhq/snowid-rust/commit/16fc65a98aa96d56a9b22ed946d059b0b8165058))
* **readme:** add Simplified Chinese translation ([2ccde2e](https://github.com/rixlhq/snowid-rust/commit/2ccde2ed3d06d275186f5dda1509634f1ce797a4))
* **readme:** add Spanish translation ([d2b695a](https://github.com/rixlhq/snowid-rust/commit/d2b695ab3b31eec14a7d7d0a7302698916fb2244))
* **readme:** add Turkish translation ([eb6862e](https://github.com/rixlhq/snowid-rust/commit/eb6862e3438cff0fb9cffbc53b4e38b6857ad92f))
* **readme:** move translations to docs/translations ([7624876](https://github.com/rixlhq/snowid-rust/commit/76248768058b521bdb4606d19d1730b43ebd491a))

## [3.1.0](https://github.com/rixlhq/snowid-rust/compare/v3.0.3...v3.1.0) (2026-12-11)


### Features

* reserve IDs with fetch_add instead of a CAS retry loop ([402ee67](https://github.com/rixlhq/snowid-rust/commit/402ee674f1786dc0bde24f0f1d982eeb2495aaf3))


### Bug Fixes

* **branding:** canonical company name, domain and address ([0528157](https://github.com/rixlhq/snowid-rust/commit/052815747056cd6bb6857c11f339c5d70885f9ea))
* **branding:** use canonical company name Rixl Inc., rixl.com and Wilmington DE address ([0520d9e](https://github.com/rixlhq/snowid-rust/commit/0520d9e591513b281c6e331ab5dc08bda27d6421))

## [3.0.3](https://github.com/rixlhq/snowid-rust/compare/v3.0.2...v3.0.3) (2026-10-07)


### Bug Fixes

* **clippy:** satisfy pedantic lints for all targets on rust 1.99 ([a398adf](https://github.com/rixlhq/snowid-rust/commit/a398adfde99fa477f5d0ad49a6a7bf3cdfc4d56b))
* **lefthook:** root toml glob, no args to clippy, staged sloc check ([82a1f48](https://github.com/rixlhq/snowid-rust/commit/82a1f481408a1fd3234c30ed82c0728f5e9acecd))
* **mise:** edition-aware fmt, fetch deps in setup, staged sloc task ([651865f](https://github.com/rixlhq/snowid-rust/commit/651865f8cd03bde32aa6140964de2d7ba16c25a1))
* review findings, mise-provisioned CI, all-targets clippy clean ([0e5d6c2](https://github.com/rixlhq/snowid-rust/commit/0e5d6c24c37c457dae2bf65a1b61e049d86cac9c))

## [3.0.2](https://github.com/rixlhq/snowid-rust/compare/v3.0.1...v3.0.2) (2026-09-15)


### Build System

* **deps:** bump base62 from 2.2.4 to 2.2.6 in the dependencies group ([09b0295](https://github.com/rixlhq/snowid-rust/commit/09b0295c5d4a392fd80c73f9b03d073d754c0695))

## [3.0.1](https://github.com/rixlhq/snowid-rust/compare/v3.0.0...v3.0.1) (2026-05-31)


### Bug Fixes

* **docs:** add missing backticks to doc comments ([71cfcbf](https://github.com/rixlhq/snowid-rust/commit/71cfcbf8ecd9d3f85d98ebb46f2bcaf3048e8eb5))
* **lints:** address clippy warnings in config module ([9ec4c53](https://github.com/rixlhq/snowid-rust/commit/9ec4c536853325268e871288a2d906a73e046438))
* **lints:** resolve lint_groups_priority error in Cargo.toml ([ef2c8ac](https://github.com/rixlhq/snowid-rust/commit/ef2c8acd6c7765af4509f55b223c1404b901f65c))
* **perf:inline:** replace inline(always) with inline on hot path only ([b6b71ec](https://github.com/rixlhq/snowid-rust/commit/b6b71ecb99d26ad7adfe3feccca7cbc3b3fe7d8d))

## [3.0.0](https://github.com/rixlhq/snowid-rust/compare/v2.1.0...v3.0.0) (2026-05-22)


### ⚠ BREAKING CHANGES

* fold logical generation into generate
* remove legacy waiting APIs

### Features

* fold logical generation into generate ([16f2b97](https://github.com/rixlhq/snowid-rust/commit/16f2b97b10f9502ba695cf30295c1cc116e3068b))
* **generator:** add logical timestamp generation ([e3427e4](https://github.com/rixlhq/snowid-rust/commit/e3427e4a1cafaed4b5dde6276cf7cd6d125dd0c6))
* **generator:** add nonblocking batch generation ([1dcbbff](https://github.com/rixlhq/snowid-rust/commit/1dcbbffd2496734d0df540e0a740ba7a86bf6cc2))
* **generator:** make logical generation the default ([8ce15d7](https://github.com/rixlhq/snowid-rust/commit/8ce15d783111a1ca4543d7e3899d91f2e02d907e))
* remove legacy waiting APIs ([8a9f71e](https://github.com/rixlhq/snowid-rust/commit/8a9f71ed568f444d02b4382f9673acb40995b57c))


### Bug Fixes

* **generator:** guard epoch and strict future-state semantics ([a64c5eb](https://github.com/rixlhq/snowid-rust/commit/a64c5eb4994a4958217677bda42d9171daa2dc19))
* **generator:** refine try API exhaustion handling ([7252ca7](https://github.com/rixlhq/snowid-rust/commit/7252ca7f5c16093a01de4865d62fd528a82bbf68))
* **generator:** stop try APIs on future logical state ([3370766](https://github.com/rixlhq/snowid-rust/commit/3370766178227472d8d8f49663db7b6f813720ce))


### Performance Improvements

* **bench:** add focused hotspot benchmarks ([43be5a6](https://github.com/rixlhq/snowid-rust/commit/43be5a6a421b00f2649cc198239819a9b01e39a9))
* **bench:** compare batch reservation throughput ([1993fa0](https://github.com/rixlhq/snowid-rust/commit/1993fa0760a987357734c98359ded141c60bd344))
* **bench:** compare strict generation explicitly ([dbe515d](https://github.com/rixlhq/snowid-rust/commit/dbe515d0d968f1e1a979ec9c2a26a655f6dca178))
* **bench:** measure logical generation modes ([cf0adee](https://github.com/rixlhq/snowid-rust/commit/cf0adeea4c3284ffb3c394c47a06ab9fd95ebbb9))
* **bench:** remove stale overflow wait wording ([b3119ab](https://github.com/rixlhq/snowid-rust/commit/b3119abbc0bca35a2ddb0c16295990da075f7dcc))

## [2.1.0](https://github.com/rixlhq/snowid-rust/compare/v2.0.3...v2.1.0) (2026-05-21)


### Features

* use strong CAS in cas_state to avoid spurious failures under contention ([952ed05](https://github.com/rixlhq/snowid-rust/commit/952ed05df8f133c2159a85afe0572762185d2314))


### Bug Fixes

* add must_use attribute to config/extractor functions ([d3d4d04](https://github.com/rixlhq/snowid-rust/commit/d3d4d04bdd0a69ef9cd7a049f4551c76661a7969))
* apply subagent clippy fixes for pattern_type_mismatch and const fn ([a713f54](https://github.com/rixlhq/snowid-rust/commit/a713f54f9bc3858e0dd6def74a5e35bdc3b34cdd))
* apply use_self and wildcard_enum_match_arm lints ([25449a4](https://github.com/rixlhq/snowid-rust/commit/25449a4a4132ed91fdfc0c4556fdcc4c3b3dd1a0))
* avoid sleeping after failed CAS on new millisecond claim in slow path ([6665fd8](https://github.com/rixlhq/snowid-rust/commit/6665fd822e5a4e4f0bcf67b2391cd4143e688c82))
* inline format args in SnowIDError display ([b93921d](https://github.com/rixlhq/snowid-rust/commit/b93921d9fd79f8e0ca722f0e17d73b752ea75a50))
* mark pure config/extractor functions as const ([ba24e36](https://github.com/rixlhq/snowid-rust/commit/ba24e36d6de9ee43629ab12f8524b6421e8299fc))
* resolve clippy warnings in base62.rs and time.rs ([a84533b](https://github.com/rixlhq/snowid-rust/commit/a84533b06c40e695f3caedfcc79e9d12e0a8ba8e))
* resolve clippy warnings in config/mod.rs ([a237705](https://github.com/rixlhq/snowid-rust/commit/a237705fb19b075169dfebb72567f46afeae9535))
* retry immediately on same-millisecond CAS contention in slow path ([b6e07ae](https://github.com/rixlhq/snowid-rust/commit/b6e07aee84bea9c333546b9a00c785cae5765d62))


### Performance Improvements

* **generator:** minimize nesting and resolve all remaining Clippy warnings across tests and examples ([833382c](https://github.com/rixlhq/snowid-rust/commit/833382c4dbe6e01b0691c80346a41b2862c891f0))
* **generator:** revert to compare_exchange_weak and optimize CAS sequence increment ([40424dd](https://github.com/rixlhq/snowid-rust/commit/40424dd6914da42d9ee1d16e5d687a0e0461d4de))

## [2.0.3](https://github.com/qeeqez/snowid-rust/compare/v2.0.2...v2.0.3) (2026-03-31)


### Bug Fixes

* **deps:** bump base62 from 2.2.3 to 2.2.4 in the dependencies group ([cc3eee2](https://github.com/qeeqez/snowid-rust/commit/cc3eee2eba2bf96403bc188fdfc3dd0fb2e7e8d4))

## [2.0.2](https://github.com/qeeqez/snowid-rust/compare/v2.0.1...v2.0.2) (2026-02-26)


### Bug Fixes

* get back release please builds ([2dde501](https://github.com/qeeqez/snowid-rust/commit/2dde50103126e9c817ff0b551b3af1d8748b9892))

## [2.0.0](https://github.com/qeeqez/snowid-rust/compare/v1.0.1...v2.0.0) (2026-01-30)


### ⚠ BREAKING CHANGES

* **perf:** optimize generator with combined atomic state and precomputed fields
* 1.0.0
* removed thiserror dependency

### release

* 1.0.0 ([fec917c](https://github.com/qeeqez/snowid-rust/commit/fec917c29455a25626a789c33e21bb042d410921))


### Features

* **perf:** optimize generate() with inline timestamp advancement ([693bbc2](https://github.com/qeeqez/snowid-rust/commit/693bbc2a0e5e4715bd04045aa71469b4d609d8d1))
* **perf:** optimize generator with combined atomic state and precomputed fields ([f081941](https://github.com/qeeqez/snowid-rust/commit/f081941eb0822805a783cfd7c8542537e3b29155))
* performance optimizations and zero-allocation base62 API ([f4090fc](https://github.com/qeeqez/snowid-rust/commit/f4090fc5905c0f385bda6042d98da9649fd24e9b))


### Bug Fixes

* replace absurd u16::MAX comparison with config max value ([6d91c8b](https://github.com/qeeqez/snowid-rust/commit/6d91c8b47fc6afb9f5a3f2b5dd1ba79c3c921019))
* revert coarsetime optimization to fix timestamp accuracy ([0179c89](https://github.com/qeeqez/snowid-rust/commit/0179c8919eeeec33baa549ada77c7d0d0611055f))
* silence false positive dead_code warnings for test-used methods ([766ec68](https://github.com/qeeqez/snowid-rust/commit/766ec6844a899b46ddfb578b747b2966f0f112f7))
* update readme ([58fbcc4](https://github.com/qeeqez/snowid-rust/commit/58fbcc4afa3096511a5e2239c61fdf735e6a66c4))


### Performance Improvements

* optimize ID generation with advanced techniques and rust 2024 features (~5-10% faster) ([23dcc2f](https://github.com/qeeqez/snowid-rust/commit/23dcc2fea9aa34fbe1bfc21d2bc9e4ca11c61b35))

## [1.0.1](https://github.com/qeeqez/snowid-rust/compare/v1.0.0...v1.0.1) (2026-01-29)


### Bug Fixes

* update readme ([58fbcc4](https://github.com/qeeqez/snowid-rust/commit/58fbcc4afa3096511a5e2239c61fdf735e6a66c4))

## [1.0.0](https://github.com/qeeqez/snowid-rust/compare/v0.3.0...v1.0.0) (2026-01-29)

### ⚠ BREAKING CHANGES

*   **deps:** Removed `thiserror` dependency to reduce binary size and compile times. Error types now implement `std::error::Error` directly.
*   **api:** Base62 encoding now encourages zero-allocation patterns.

### Features

*   **base62:** Added zero-allocation APIs `base62::encode_array` and `base62::encode_into` for high-performance encoding without heap allocation.
*   **core:** Integrated `coarsetime` for ~20x faster time queries (hybrid monotonic/wall-clock approach).
*   **concurrency:** Improved thread-safety and performance using optimized lock-free patterns for high-contention scenarios.
*   **config:** Enhanced spin-wait configuration for finer control over latency during sequence overflow.
*   **modernization:** Updated code to use Rust 2024 edition features.

### Performance Improvements

*   **optimization:** Significant reduction in generation latency (sub-350ns/op) via hot-path optimizations.
*   **memory:** Elimination of heap allocations in core generation paths.

### Bug Fixes

*   **ci:** Fixed formatting issues and streamlined CI workflows.
*   **deps:** Updated `chrono`, `base62`, and `criterion` to latest stable versions.

### Miscellaneous

*   **ci:** Migrated to `release-please` for automated semantic versioning and changelog generation.
*   **docs:** Comprehensive documentation updates including new zero-allocation examples and benchmark results.
