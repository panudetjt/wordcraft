// src/brk/mod.rs — Public word-break API.
//
// All code in this module is gated behind the `word-break` Cargo feature.

#![cfg(feature = "word-break")]

pub mod brk_common;
pub mod brk_ctype;
pub mod maximal;
pub mod trie;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use brk_ctype::{brk_class, brk_op, BrkClass, BrkOp};
use maximal::brk_maximal_do;
use trie::Trie;

// Embed the generated dictionary (produced by build.rs).
include!(concat!(env!("OUT_DIR"), "/trie_data.rs"));

const MAX_ACRONYM_FRAG_LEN: usize = 3;

// ---------------------------------------------------------------------------
// ThBrk
// ---------------------------------------------------------------------------

/// Dictionary-based Thai word breaker.
///
/// # Example
/// ```rust,ignore
/// let brk = ThBrk::new();
/// let positions = brk.find_breaks(b"\xa1\xd2\xc7"); // กาว
/// ```
pub struct ThBrk {
    trie: Trie,
}

impl ThBrk {
    /// Create a new word breaker loaded with the built-in dictionary.
    pub fn new() -> Self {
        Self { trie: Trie::from_sorted_words(DICT_WORDS) }
    }

    /// Find word-break positions in a TIS-620-encoded byte slice.
    ///
    /// Returns a sorted list of byte offsets at which word boundaries fall.
    /// The final boundary at `s.len()` is NOT included.
    ///
    /// This is a port of `th_brk_find_breaks()` from thbrk.c.
    pub fn find_breaks(&self, s: &[u8]) -> Vec<usize> {
        if s.is_empty() {
            return Vec::new();
        }

        let max_pos = s.len();
        let mut positions: Vec<usize> = Vec::new();

        // Current pointer into `s` (byte index).
        let mut p_idx: usize = 1; // start at 1, C loop is `while (*++p)`
        let mut chunk_start: usize = 0;
        let mut acronym_end: usize = 0;

        let mut prev_class = brk_class(s[0]);
        let mut effective_class = prev_class;

        while p_idx < s.len() && positions.len() < max_pos {
            let p_byte = s[p_idx];
            let mut new_class = brk_class(p_byte);

            // ----------------------------------------------------------------
            // Acronym handling (Thai / Alpha chunks containing '.').
            // ----------------------------------------------------------------
            if prev_class == BrkClass::Thai || prev_class == BrkClass::Alpha {
                if p_byte == b'.' && (p_idx - acronym_end) <= MAX_ACRONYM_FRAG_LEN {
                    // The '.' after Thai/Alpha is treated as part of the
                    // same class (acronym fragment separator).
                    new_class = prev_class;
                    acronym_end = p_idx + 1;
                } else if acronym_end > chunk_start {
                    // An acronym was being tracked.
                    if new_class != prev_class || (p_idx - acronym_end) > MAX_ACRONYM_FRAG_LEN {
                        // End of chunk or non-acronym word starts; jump back
                        // to the acronym end.
                        prev_class = brk_class(b'.');
                        effective_class = prev_class;
                        p_idx = acronym_end;
                        chunk_start = p_idx;
                        acronym_end = p_idx;
                        new_class = brk_class(s[p_idx]);
                    }
                }
            }

            // ----------------------------------------------------------------
            // Break Thai chunk when we leave it.
            // ----------------------------------------------------------------
            if prev_class == BrkClass::Thai && new_class != BrkClass::Thai && p_idx > chunk_start {
                let chunk = &s[chunk_start..p_idx];
                let n_before = positions.len();
                let remaining = max_pos - positions.len();
                let mut sub = brk_maximal_do(chunk, &self.trie, remaining);

                // Adjust sub-positions to be relative to the full string.
                for sp in &mut sub {
                    *sp += chunk_start;
                }
                positions.extend_from_slice(&sub);

                // Remove the last break if it falls exactly at p_idx
                // (i.e., right at the boundary between this Thai chunk and
                // what follows — that boundary is handled by the table lookup).
                if positions.len() > n_before && *positions.last().unwrap() == p_idx {
                    positions.pop();
                }

                if positions.len() >= max_pos {
                    break;
                }
            }

            // Reset chunk tracking on class change.
            if new_class != prev_class {
                chunk_start = p_idx;
                acronym_end = p_idx;
            }

            // ----------------------------------------------------------------
            // Table-driven break decision.
            // ----------------------------------------------------------------
            let op = brk_op(effective_class, new_class);
            match op {
                BrkOp::Allowed => {
                    // Don't break on \r\n (treat CRLF as one line ending).
                    if !(p_byte == b'\n' && p_idx > 0 && s[p_idx - 1] == b'\r') {
                        positions.push(p_idx);
                    }
                }
                BrkOp::Indirect => {
                    // Break only if preceded by space.
                    if prev_class == BrkClass::Space {
                        positions.push(p_idx);
                    }
                }
                BrkOp::Prohibited => {}
            }

            prev_class = new_class;
            if op == BrkOp::Allowed || new_class != BrkClass::Space {
                effective_class = new_class;
            }

            p_idx += 1;
        }

        // ----------------------------------------------------------------
        // Break the last Thai chunk (if the string ends in Thai).
        // ----------------------------------------------------------------
        if prev_class == BrkClass::Thai && acronym_end <= chunk_start && positions.len() < max_pos {
            let chunk = &s[chunk_start..s.len()];
            let remaining = max_pos - positions.len();
            let mut sub = brk_maximal_do(chunk, &self.trie, remaining);
            for sp in &mut sub {
                *sp += chunk_start;
            }
            positions.extend_from_slice(&sub);

            // Remove last break if at string end.
            if positions.last() == Some(&s.len()) {
                positions.pop();
            }
        }

        positions
    }

    /// Insert word-break delimiters into a TIS-620-encoded byte slice.
    ///
    /// Returns a new byte vector with `delim` inserted at every break point.
    pub fn insert_breaks(&self, s: &[u8], delim: &[u8]) -> Vec<u8> {
        let breaks = self.find_breaks(s);
        let mut out = Vec::with_capacity(s.len() + breaks.len() * delim.len());
        let mut prev = 0usize;
        for bp in &breaks {
            out.extend_from_slice(&s[prev..*bp]);
            out.extend_from_slice(delim);
            prev = *bp;
        }
        out.extend_from_slice(&s[prev..]);
        out
    }

    /// Segment a UTF-8 Thai string into word slices.
    ///
    /// Converts to TIS-620, finds breaks, then maps positions back to the
    /// UTF-8 source.  Only works correctly when the input is entirely within
    /// the Thai / ASCII range that round-trips through TIS-620.
    pub fn segment<'a>(&self, s: &'a str) -> Vec<&'a str> {
        // Convert UTF-8 to TIS-620.
        let tis: Vec<u8> = s
            .chars()
            .filter_map(|c| {
                let u = c as u32;
                if u < 0x80 {
                    Some(u as u8)
                } else if u >= 0x0e01 && u <= 0x0e5b {
                    // Thai Unicode -> TIS-620: offset by (0x0e00 - 0xa0) = 0x0d60
                    // TIS = u - 0x0e00 + 0xa0
                    let tis_val = (u - 0x0e00 + 0xa0) as u8;
                    Some(tis_val)
                } else {
                    None // skip unmappable characters
                }
            })
            .collect();

        let breaks = self.find_breaks(&tis);

        // Map TIS-620 byte offsets back to UTF-8 byte offsets.
        // Since each Thai char is 1 TIS byte but 3 UTF-8 bytes, we need
        // to build a mapping.
        let utf8_offsets: Vec<usize> = s.char_indices().map(|(byte_off, _)| byte_off).collect();
        // Push past-the-end offset.
        let total_chars = tis.len();

        let mut result = Vec::new();
        let mut prev_char = 0usize;
        for bp in &breaks {
            let bp_char = *bp;
            if bp_char > prev_char && bp_char <= total_chars {
                let start = if prev_char < utf8_offsets.len() { utf8_offsets[prev_char] } else { s.len() };
                let end = if bp_char < utf8_offsets.len() { utf8_offsets[bp_char] } else { s.len() };
                if start < end {
                    result.push(&s[start..end]);
                }
            }
            prev_char = bp_char;
        }
        // Final segment.
        if prev_char < total_chars {
            let start = if prev_char < utf8_offsets.len() { utf8_offsets[prev_char] } else { s.len() };
            if start < s.len() {
                result.push(&s[start..]);
            }
        }

        result
    }
}

impl Default for ThBrk {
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
    fn creates_ok() {
        let _brk = ThBrk::new();
    }

    #[test]
    fn empty_string() {
        let brk = ThBrk::new();
        assert!(brk.find_breaks(&[]).is_empty());
    }

    #[test]
    fn ascii_words_space_separated() {
        let brk = ThBrk::new();
        // "hello world" — space between two Alpha chunks -> one break at ' '.
        let s = b"hello world";
        let pos = brk.find_breaks(s);
        // There should be a break at position 5 (before ' ') or 6 (after ' ').
        // The table yields Allowed for Alpha->Space, so break at 5.
        assert!(!pos.is_empty(), "expected at least one break");
    }

    #[test]
    fn insert_breaks_ascii() {
        let brk = ThBrk::new();
        let s = b"hello world";
        let out = brk.insert_breaks(s, b"|");
        // Should contain '|' somewhere.
        assert!(out.contains(&b'|'));
    }

    // Basic Thai test: ยันสักดิ์ in TIS-620
    // ย=0xc2 ั=0xd1 น=0xb9 ส=0xca ั=0xd1 ก=0xa1 ด=0xb4 ิ=0xd4 ์=0xec
    #[test]
    fn thai_does_not_panic() {
        let brk = ThBrk::new();
        let s: &[u8] = &[0xc2, 0xd1, 0xb9, 0xca, 0xd1, 0xa1, 0xb4, 0xd4, 0xec];
        let _pos = brk.find_breaks(s);
        // Just ensure it completes without panic; positions depend on dict.
    }

    #[test]
    fn single_thai_word_in_dict() {
        // ก า  in TIS-620: 0xa1 0xd2
        // "กา" (crow) should be in the dictionary.
        let brk = ThBrk::new();
        let s = &[0xa1u8, 0xd2]; // กา
        let pos = brk.find_breaks(s);
        // A single word -> no internal breaks.
        assert!(pos.is_empty(), "single word 'กา' should have no internal breaks, got {:?}", pos);
    }
}
