//!
//! [`th_wnormalize`] is the Unicode (`&str`) equivalent of
//! [`crate::str_norm::th_normalize`] for TIS-620 `&[u8]`.
//!
//! The algorithm processes the input in chunks:
//! - **TIS-620-convertible** runs are converted to TIS-620, normalized, then
//!   converted back to Unicode.
//! - **Non-convertible** characters (CJK, Latin extended, etc.) are passed
//!   through unchanged.

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};

use crate::str_norm::th_normalize;
use crate::wchar::{th_tis2uni, th_uni2tis};

// ---------------------------------------------------------------------------
// th_wnormalize
// ---------------------------------------------------------------------------

/// Normalize a Unicode Thai string.
///
/// Corrects combining-character order and removes excessive combining marks,
/// following the same rules as [`crate::str_norm::th_normalize`] but
/// operating on a Rust `&str` (UTF-8) rather than a TIS-620 `&[u8]`.
///
/// Non-Thai / non-ASCII characters that have no TIS-620 mapping are passed
/// through unmodified.
///
/// # Example
/// ```rust
/// use libthai::wstr::th_wnormalize;
/// // Mis-ordered: consonant + tone-first + upper-vowel
/// // After normalize the vowel should precede the tone.
/// let s = "\u{0E01}\u{0E48}\u{0E34}"; // ก + ่ + ิ (tone before vowel)
/// let n = th_wnormalize(s);
/// assert_ne!(n, s); // order was corrected
/// ```
pub fn th_wnormalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while chars.peek().is_some() {
        // Try to collect a run of TIS-620-convertible characters.
        let tis_chunk: Vec<u8> = {
            let mut v = Vec::new();
            while let Some(&c) = chars.peek() {
                match th_uni2tis(c) {
                    Some(b) => {
                        v.push(b);
                        chars.next();
                    }
                    None => break,
                }
            }
            v
        };

        if !tis_chunk.is_empty() {
            // Normalize the TIS chunk.
            let normalized = th_normalize(&tis_chunk);
            // Convert each byte back to a Unicode char.
            for &b in &normalized {
                // th_tis2uni never fails for a valid TIS-620 byte that we
                // just produced from th_uni2tis, but fall back gracefully.
                if let Some(uc) = th_tis2uni(b) {
                    out.push(uc);
                }
            }
        }

        // Collect a run of non-convertible characters and pass them through.
        while let Some(&c) = chars.peek() {
            if th_uni2tis(c).is_some() {
                break; // back to TIS chunk handling
            }
            out.push(c);
            chars.next();
        }
    }

    out
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string() {
        assert_eq!(th_wnormalize(""), "");
    }

    #[test]
    fn ascii_passthrough() {
        assert_eq!(th_wnormalize("hello"), "hello");
    }

    #[test]
    fn non_tis_passthrough() {
        // CJK characters have no TIS-620 mapping → passed through unchanged.
        assert_eq!(th_wnormalize("中文"), "中文");
    }

    #[test]
    fn single_thai_consonant_unchanged() {
        // ก (U+0E01) → normalizes to itself
        assert_eq!(th_wnormalize("ก"), "ก");
    }

    #[test]
    fn consonant_with_above_vowel_unchanged() {
        // กิ (ก + ิ) is already in canonical order → unchanged
        assert_eq!(th_wnormalize("กิ"), "กิ");
    }

    #[test]
    fn reorder_tone_before_above_vowel() {
        // ก + ่ (MAI EK, tone, level 2) + ิ (SARA I, above vowel, level 1)
        // Correct order: consonant → above vowel → tone mark
        // Input has tone before vowel → normalize should reorder.
        let misordered = "\u{0E01}\u{0E48}\u{0E34}"; // ก่ิ
        let normalized = "\u{0E01}\u{0E34}\u{0E48}"; // กิ่
        assert_eq!(th_wnormalize(misordered), normalized);
    }

    #[test]
    fn mixed_thai_and_non_tis() {
        // Thai + CJK: Thai part is normalized, CJK passed through.
        let s = "ก中文ข";
        let n = th_wnormalize(s);
        assert!(n.contains('中'));
        assert!(n.contains('ก'));
        assert!(n.contains('ข'));
    }
}
