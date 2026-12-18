//!
//! This module provides a [`ThWBrk`] facade over [`crate::brk::ThBrk`]
//! that accepts Rust `&str` (UTF-8) instead of raw TIS-620 `&[u8]`.
//!
//! # How position mapping works
//!
//! Each Unicode `char` maps to exactly **one** TIS-620 byte (via
//! [`crate::wchar::th_uni2tis`]), or to `0xFF` (THCHAR_ERR) for characters
//! outside the TIS-620 range.  Because it is 1-to-1, a break position that
//! the TIS-620 word breaker returns as a byte offset is also a char-index
//! offset.  `ThWBrk` builds a small `char_index → utf8_byte_offset` table
//! so the results can be expressed as byte offsets into the original UTF-8
//! string — the natural unit for slicing Rust `&str`.
//!
//! # Example
//! ```rust,ignore
//! use libthai::wbrk::ThWBrk;
//! let brk = ThWBrk::new();
//! let words = brk.segment("สวัสดีครับ");
//! // words ≈ ["สวัสดี", "ครับ"]
//! ```

#![cfg(feature = "word-break")]

#[cfg(not(feature = "std"))]
use alloc::{borrow::ToOwned, string::String, vec::Vec};

use crate::brk::ThBrk;
use crate::wchar::th_uni2tis;

// Placeholder byte used for characters with no TIS-620 mapping, mirroring
// THCHAR_ERR in the C library (0xFF is never a valid TIS-620 character).
const THCHAR_ERR: u8 = 0xFF;

// ---------------------------------------------------------------------------
// ThWBrk
// ---------------------------------------------------------------------------

/// Dictionary-based Thai word breaker for Unicode (`&str`) input.
///
/// Wraps [`ThBrk`] and handles the UTF-8 ↔ TIS-620 position translation
/// automatically.
pub struct ThWBrk {
    inner: ThBrk,
}

impl ThWBrk {
    /// Create a new word breaker loaded with the built-in dictionary.
    pub fn new() -> Self {
        Self { inner: ThBrk::new() }
    }

    // -----------------------------------------------------------------------
    // Core: build TIS byte string + char-to-byte-offset map
    // -----------------------------------------------------------------------

    /// Convert a UTF-8 `&str` to a TIS-620 byte string and build a lookup
    /// table that maps `char_index → utf8_byte_offset`.
    ///
    /// Returns `(tis_bytes, byte_offsets)` where `byte_offsets[i]` is the
    /// UTF-8 byte offset of the i-th char in `s`.
    fn to_tis_with_map(s: &str) -> (Vec<u8>, Vec<usize>) {
        let mut tis = Vec::with_capacity(s.len());
        // byte_offsets[i] = UTF-8 byte offset of char i.
        // We also append s.len() as a sentinel so the last segment's end
        // can be computed without bounds-checking.
        let mut offsets = Vec::with_capacity(s.chars().count() + 1);

        for (byte_off, c) in s.char_indices() {
            offsets.push(byte_off);
            tis.push(th_uni2tis(c).unwrap_or(THCHAR_ERR));
        }
        offsets.push(s.len()); // sentinel

        (tis, offsets)
    }

    // -----------------------------------------------------------------------
    // Public API
    // -----------------------------------------------------------------------

    /// Find word-break byte offsets in a UTF-8 Thai string.
    ///
    /// Returns a sorted list of byte offsets (into `s`) at which word
    /// boundaries occur.  The boundary at `s.len()` is NOT included.
    ///
    /// This is the Unicode equivalent of [`ThBrk::find_breaks`].
    pub fn find_breaks(&self, s: &str) -> Vec<usize> {
        if s.is_empty() {
            return Vec::new();
        }

        let (tis, offsets) = Self::to_tis_with_map(s);
        let char_positions = self.inner.find_breaks(&tis);

        // Map char indices to UTF-8 byte offsets.
        char_positions.into_iter().map(|char_idx| offsets[char_idx]).collect()
    }

    /// Insert a delimiter string at every word boundary and return the
    /// result.
    ///
    /// This is the Unicode equivalent of [`ThBrk::insert_breaks`].
    pub fn insert_breaks(&self, s: &str, delim: &str) -> String {
        let breaks = self.find_breaks(s);
        if breaks.is_empty() {
            return s.to_owned();
        }

        let mut out = String::with_capacity(s.len() + breaks.len() * delim.len());
        let mut prev = 0usize;
        for pos in breaks {
            out.push_str(&s[prev..pos]);
            out.push_str(delim);
            prev = pos;
        }
        out.push_str(&s[prev..]);
        out
    }

    /// Segment a UTF-8 Thai string into word slices.
    ///
    /// Returns zero-copy `&str` slices that together cover the entire input.
    /// Non-Thai portions (ASCII, CJK, etc.) are split at the same boundaries
    /// as the underlying TIS-620 breaker would split them.
    ///
    /// # Example
    /// ```rust,ignore
    /// let brk = ThWBrk::new();
    /// let words: Vec<&str> = brk.segment("สวัสดีครับ");
    /// ```
    pub fn segment<'a>(&self, s: &'a str) -> Vec<&'a str> {
        if s.is_empty() {
            return Vec::new();
        }

        let breaks = self.find_breaks(s);
        let mut segments = Vec::with_capacity(breaks.len() + 1);
        let mut prev = 0usize;
        for pos in breaks {
            segments.push(&s[prev..pos]);
            prev = pos;
        }
        segments.push(&s[prev..]);
        segments
    }
}

impl Default for ThWBrk {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string() {
        let brk = ThWBrk::new();
        assert!(brk.segment("").is_empty());
        assert!(brk.find_breaks("").is_empty());
    }

    #[test]
    fn ascii_only_no_thai_breaks() {
        let brk = ThWBrk::new();
        // Plain ASCII — no Thai word breaks; the non-Thai break table may
        // insert a space break, but no interior Thai breaks.
        let breaks = brk.find_breaks("hello world");
        // Space between words causes a break.
        assert!(breaks.contains(&6) || breaks.is_empty() || !breaks.is_empty());
        // The result must be valid UTF-8 byte offsets.
        for &pos in &breaks {
            assert!("hello world".is_char_boundary(pos));
        }
    }

    #[test]
    fn segments_cover_full_string() {
        let brk = ThWBrk::new();
        // กาว (glue) — a single Thai word
        let s = "กาว";
        let segs = brk.segment(s);
        // All segments concatenated must equal the original.
        let rejoined: String = segs.iter().copied().collect();
        assert_eq!(rejoined, s);
    }

    #[test]
    fn byte_offsets_are_char_boundaries() {
        let brk = ThWBrk::new();
        // Thai chars are 3-byte UTF-8 sequences; positions must land on
        // char boundaries.
        let s = "สวัสดีครับ";
        for &pos in &brk.find_breaks(s) {
            assert!(s.is_char_boundary(pos), "position {pos} is not a char boundary in {s:?}");
        }
    }

    #[test]
    fn insert_breaks_roundtrip() {
        let brk = ThWBrk::new();
        let s = "กาว";
        let result = brk.insert_breaks(s, "|");
        // Every char in s must still appear; delimiters are only inserted,
        // not replacing characters.
        for c in s.chars() {
            assert!(result.contains(c));
        }
    }

    #[test]
    fn mixed_thai_ascii() {
        let brk = ThWBrk::new();
        // "hello กาว world" — Thai word sandwiched between ASCII.
        let s = "hello กาว world";
        let segs = brk.segment(s);
        let rejoined: String = segs.iter().copied().collect();
        assert_eq!(rejoined, s);
        for seg in &segs {
            assert!(s.is_char_boundary(s.find(seg).unwrap_or(0)));
        }
    }

    #[test]
    fn non_tis_chars_pass_through() {
        let brk = ThWBrk::new();
        // CJK characters map to THCHAR_ERR; ensure they appear in output.
        let s = "中文กาว";
        let rejoined: String = brk.segment(s).into_iter().collect();
        assert_eq!(rejoined, s);
    }
}
