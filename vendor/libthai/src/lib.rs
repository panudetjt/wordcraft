//! libthai-rs — Pure Rust port of libthai (Thai Language Support Library)
//!
//! # Features
//! - `std` *(default)*: link against the standard library.
//! - `alloc`: enable heap-dependent modules (`str_norm`, `cell`, `coll`, `rend`) without full std.
//! - `word-break`: enable the dictionary-based word-breaker (implies `alloc`).

#![cfg_attr(not(feature = "std"), no_std)]
#![allow(dead_code)]

// When std is disabled, bring in the alloc crate for Vec/String.
#[cfg(all(not(feature = "std"), feature = "alloc"))]
extern crate alloc;

// Pure-core modules: no heap, work in any no_std context.
pub mod ctype;
pub mod tis;
pub mod wchar;
pub mod wctype;
pub mod wtt;

// Alloc-dependent modules: require Vec / String.
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod cell;
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod coll;
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod inp;
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod rend;
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod str_norm;

// std-dependent modules: return owned String.
#[cfg(any(feature = "std", feature = "alloc"))]
pub mod wstr;

#[cfg(feature = "word-break")]
pub mod brk;

#[cfg(feature = "word-break")]
pub mod wbrk;
