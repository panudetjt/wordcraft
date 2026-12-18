//! Wide-character (Unicode `char`) Thai classification predicates.
//!
//! Each function mirrors its `th_wc*` counterpart from `thwctype.c`:
//! convert `char` → TIS-620 via [`crate::wchar::th_uni2tis`], then
//! dispatch to the corresponding byte-level predicate from [`crate::ctype`].
//!
//! All functions return `false` for characters that have no TIS-620
//! mapping (i.e. outside the Thai/ASCII range).

use crate::ctype;
use crate::wchar::th_uni2tis;

// ---------------------------------------------------------------------------
// Helper — convert char to TIS byte, or return 0 (which is always false for
// every predicate that checks Thai-specific bits).
// ---------------------------------------------------------------------------

#[inline]
fn tis(c: char) -> u8 {
    th_uni2tis(c).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Predicates
// ---------------------------------------------------------------------------

/// Returns `true` if `c` has a valid TIS-620 / ISO 8859-11 mapping.
#[inline]
pub fn th_wcistis(c: char) -> bool {
    th_uni2tis(c).is_some()
}

/// Returns `true` if `c` is a Thai character (U+0E00–U+0E7F range with a
/// TIS-620 mapping).
#[inline]
pub fn th_wcisthai(c: char) -> bool {
    ctype::th_isthai(tis(c))
}

/// Returns `true` if `c` is an ASCII (English) character.
#[inline]
pub fn th_wciseng(c: char) -> bool {
    ctype::th_iseng(tis(c))
}

// --- Thai letter categories ------------------------------------------------

/// Returns `true` if `c` is a Thai consonant.
#[inline]
pub fn th_wcisthcons(c: char) -> bool {
    ctype::th_isthcons(tis(c))
}

/// Returns `true` if `c` is a Thai vowel (any position).
#[inline]
pub fn th_wcisthvowel(c: char) -> bool {
    ctype::th_isthvowel(tis(c))
}

/// Returns `true` if `c` is a Thai tone mark.
#[inline]
pub fn th_wcisthtone(c: char) -> bool {
    ctype::th_isthtone(tis(c))
}

/// Returns `true` if `c` is a Thai diacritic.
#[inline]
pub fn th_wcisthdiac(c: char) -> bool {
    ctype::th_isthdiac(tis(c))
}

/// Returns `true` if `c` is a Thai digit (๐–๙).
#[inline]
pub fn th_wcisthdigit(c: char) -> bool {
    ctype::th_isthdigit(tis(c))
}

/// Returns `true` if `c` is a Thai punctuation character.
#[inline]
pub fn th_wcisthpunct(c: char) -> bool {
    ctype::th_isthpunct(tis(c))
}

// --- Thai consonant shape categories ---------------------------------------

/// Returns `true` if `c` is a tailless Thai consonant.
#[inline]
pub fn th_wcistaillesscons(c: char) -> bool {
    ctype::th_istaillesscons(tis(c))
}

/// Returns `true` if `c` is an overshoot Thai consonant (stem above ascender).
#[inline]
pub fn th_wcisovershootcons(c: char) -> bool {
    ctype::th_isovershootcons(tis(c))
}

/// Returns `true` if `c` is an undershoot Thai consonant (stem below baseline).
#[inline]
pub fn th_wcisundershootcons(c: char) -> bool {
    ctype::th_isundershootcons(tis(c))
}

/// Returns `true` if `c` is an undersplit Thai consonant (split below
/// baseline).
#[inline]
pub fn th_wcisundersplitcons(c: char) -> bool {
    ctype::th_isundersplitcons(tis(c))
}

// --- Thai vowel position categories ----------------------------------------

/// Returns `true` if `c` is a Thai leading vowel (precedes the consonant).
#[inline]
pub fn th_wcisldvowel(c: char) -> bool {
    ctype::th_isldvowel(tis(c))
}

/// Returns `true` if `c` is a Thai following (floor) vowel.
#[inline]
pub fn th_wcisflvowel(c: char) -> bool {
    ctype::th_isflvowel(tis(c))
}

/// Returns `true` if `c` is a Thai upper vowel.
#[inline]
pub fn th_wcisupvowel(c: char) -> bool {
    ctype::th_isupvowel(tis(c))
}

/// Returns `true` if `c` is a Thai below vowel.
#[inline]
pub fn th_wcisblvowel(c: char) -> bool {
    ctype::th_isblvowel(tis(c))
}

// --- Rendering level -------------------------------------------------------

/// Returns the rendering level of `c`:
/// - `3` = above/top (MAITAIKHU / NIKHAHIT)
/// - `2` = top (tone marks)
/// - `1` = above (upper vowels)
/// - `0` = base
/// - `-1` = below (below vowels)
#[inline]
pub fn th_wcchlevel(c: char) -> i8 {
    ctype::th_chlevel(tis(c))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ko_kai_is_thai_cons() {
        // U+0E01 = ก (KO KAI)
        let c = '\u{0e01}';
        assert!(th_wcistis(c));
        assert!(th_wcisthai(c));
        assert!(th_wcisthcons(c));
        assert!(!th_wcisthtone(c));
        assert!(!th_wcisthvowel(c));
    }

    #[test]
    fn sara_e_is_leading_vowel() {
        // U+0E40 = เ (SARA E)
        let c = '\u{0e40}';
        assert!(th_wcisthai(c));
        assert!(th_wcisthvowel(c));
        assert!(th_wcisldvowel(c));
        assert!(!th_wcisthcons(c));
    }

    #[test]
    fn mai_ek_is_tone() {
        // U+0E48 = ่ (MAI EK)
        let c = '\u{0e48}';
        assert!(th_wcisthai(c));
        assert!(th_wcisthtone(c));
        assert_eq!(th_wcchlevel(c), 2);
    }

    #[test]
    fn sara_u_is_below_vowel() {
        // U+0E38 = ุ (SARA U)
        let c = '\u{0e38}';
        assert!(th_wcisupvowel(c) == false);
        assert!(th_wcisblvowel(c));
        assert_eq!(th_wcchlevel(c), -1);
    }

    #[test]
    fn ascii_is_eng_not_thai() {
        assert!(th_wciseng('A'));
        assert!(!th_wcisthai('A'));
        assert!(th_wcistis('A'));
    }

    #[test]
    fn non_tis_char_is_false_everywhere() {
        // U+4E2D (Chinese 中) has no TIS-620 mapping.
        let c = '中';
        assert!(!th_wcistis(c));
        assert!(!th_wcisthai(c));
        assert!(!th_wcisthcons(c));
        assert_eq!(th_wcchlevel(c), 0); // 0 is the default for byte 0
    }

    #[test]
    fn thai_digit_zero() {
        // U+0E50 = ๐
        let c = '\u{0e50}';
        assert!(th_wcisthdigit(c));
        assert!(!th_wcisthcons(c));
    }
}
