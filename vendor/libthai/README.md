# libthai-rs

Thai language support library for Rust — TIS-620 encoding, character classification, WTT 2.0, and dictionary-based word segmentation.

[![CI](https://github.com/nanusorn/libthai-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/nanusorn/libthai-rs/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/libthai.svg)](https://crates.io/crates/libthai)
[![docs.rs](https://docs.rs/libthai/badge.svg)](https://docs.rs/libthai)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

## Features

- **TIS-620 encoding** — constants and Unicode ↔ TIS-620 / Mac Thai / Win Thai conversion
- **Character classification** — consonants, vowels (leading/following/upper/lower), tone marks, digits, punctuation following WTT 2.0
- **WTT 2.0 I/O table** — 17 character classes, full composability matrix
- **Cell clustering** — groups TIS-620 bytes into logical typographic cells
- **Input validation** — three strictness levels (passthrough / basic / strict)
- **String normalization** — reorders combining marks into canonical cell order
- **Collation** — 4-level Thai-aware string comparison and sort-key generation
- **Rendering** — TIS-620, Mac Thai, and Windows Thai glyph shape tables
- **Unicode wrappers** — all of the above for UTF-8 `&str` / `char`
- **Word breaking** *(optional feature)* — dictionary-based Thai word segmentation embedded at compile time

## Installation

```toml
[dependencies]
# Core library (std enabled by default)
libthai = "0.1"

# With word breaking
libthai = { version = "0.1", features = ["word-break"] }

# no_std + alloc (no word breaking)
libthai = { version = "0.1", default-features = false, features = ["alloc"] }

# Bare no_std (character classification only — no heap)
libthai = { version = "0.1", default-features = false }
```

## Usage

### Character classification

```rust
use libthai::wctype::*;

assert!(th_wcisthcons('ก'));   // consonant
assert!(th_wcisldvowel('เ'));  // leading vowel
assert!(th_wcisthtone('่'));   // tone mark
assert_eq!(th_wcchlevel('ิ'), 1); // above-base level
```

### String normalization

```rust
use libthai::wstr::th_wnormalize;

// Mis-ordered: consonant + tone mark + upper vowel
let bad  = "\u{0E01}\u{0E48}\u{0E34}"; // ก่ิ
let good = "\u{0E01}\u{0E34}\u{0E48}"; // กิ่
assert_eq!(th_wnormalize(bad), good);
```

### Collation

```rust
use libthai::coll::th_strcoll;
use std::cmp::Ordering;

// Thai collation order
assert_eq!(th_strcoll(b"\xa1", b"\xa2"), Ordering::Less); // ก < ข
```

### Word breaking (requires `word-break` feature)

```rust
use libthai::wbrk::ThWBrk;

let brk = ThWBrk::new();

// Segment into words
let words = brk.segment("สวัสดีครับ");
// → ["สวัสดี", "ครับ"]

// Get byte offsets of word boundaries
let breaks = brk.find_breaks("สวัสดีครับ");

// Insert a delimiter at every word boundary
let marked = brk.insert_breaks("สวัสดีครับ", "|");
// → "สวัสดี|ครับ"
```

## Feature flags

| Flag | Default | Description |
|---|---|---|
| `std` | ✅ | Link against the standard library |
| `alloc` | — | Heap-dependent modules without full std (`cell`, `inp`, `str_norm`, `coll`, `rend`, `wstr`) |
| `word-break` | — | Dictionary-based word breaker (implies `alloc`) |

The pure-core modules (`tis`, `wtt`, `ctype`, `wchar`, `wctype`) work in any `no_std` context with no features enabled.

## Modules

| Module | Description |
|---|---|
| `tis` | TIS-620 byte constants |
| `wtt` | WTT 2.0 character classes and I/O op table |
| `ctype` | TIS-620 character classification predicates |
| `wchar` | Unicode ↔ TIS-620 / Mac / Win conversion |
| `wctype` | Unicode `char` classification predicates |
| `cell` | Logical cell clustering |
| `inp` | Input validation and correction |
| `str_norm` | TIS-620 string normalization |
| `wstr` | UTF-8 string normalization |
| `coll` | String collation and sort keys |
| `rend` | Glyph shape rendering |
| `brk` | TIS-620 word breaking (feature-gated) |
| `wbrk` | UTF-8 word breaking (feature-gated) |

## Word list

The word-break dictionary uses the [PyThaiNLP](https://github.com/PyThaiNLP/pythainlp) word list
(`words_th.txt`, 62,107 words), released under CC0-1.0 (public domain).

## Performance

Benchmarked on Apple Silicon using [Criterion](https://github.com/bheisler/criterion.rs).

| Input | libthai-rs (Rust) | libthai C 0.1.30 | Ratio |
|---|---|---|---|
| short  (~10 TIS bytes)  | 263 ns  | 305 ns  | **1.16× faster** |
| medium (~50 TIS bytes)  | 6.86 µs | 7.78 µs | **1.13× faster** |
| long  (~110 TIS bytes)  | 20.85 µs | 27.64 µs | **1.33× faster** |

```sh
cargo bench --bench bench_compare --features word-break,bench-c
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.

Word list data: [PyThaiNLP](https://github.com/PyThaiNLP/pythainlp) `words_th.txt` — CC0-1.0 (public domain).
