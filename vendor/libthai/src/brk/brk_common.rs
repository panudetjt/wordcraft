// src/brk/brk_common.rs — Common break utilities.

#![cfg(feature = "word-break")]

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

use crate::ctype::{th_isldvowel, th_isthcons, th_isthtone, th_isupvowel};
use crate::tis::{
    TIS_KO_KAI, TIS_LU, TIS_MAITAIKHU, TIS_MAI_HAN_AKAT, TIS_O_ANG, TIS_RU, TIS_SARA_A, TIS_SARA_AA, TIS_SARA_AE, TIS_SARA_E, TIS_SARA_UEE,
    TIS_THANTHAKHAT, TIS_WO_WAEN,
};

/// Compute syllable-boundary hints for a TIS-620 string.
///
/// Returns a `Vec<bool>` of the same length as `s` where `true` marks
/// positions that are valid word-start candidates (i.e., the beginning of
/// a syllable pattern).
///
pub fn brk_brkpos_hints(s: &[u8]) -> Vec<bool> {
    let len = s.len();
    let mut hints = vec![false; len];
    let mut i = 0usize;

    while i < len {
        if th_isthcons(s[i]) {
            // Consonant followed by THANTHAKHAT (silent mark) — skip 2.
            if i + 1 < len && s[i + 1] == TIS_THANTHAKHAT {
                i += 2;
            // Consonant + intermediate + THANTHAKHAT — skip 3.
            } else if i + 2 < len && s[i + 2] == TIS_THANTHAKHAT {
                i += 3;
            // Pattern: cons (≠ KO_KAI) + MAITAIKHU + (O_ANG | WO_WAEN)
            // Marks a "khun" syllable; set hint at the consonant and skip 4.
            } else if i + 2 < len && s[i] != TIS_KO_KAI && s[i + 1] == TIS_MAITAIKHU && (s[i + 2] == TIS_O_ANG || s[i + 2] == TIS_WO_WAEN) {
                hints[i] = true;
                i += 4;
            // Consonant that follows an upper vowel of the previous syllable
            // (MAI_HAN_AKAT or SARA_UEE, possibly with an intervening tone) —
            // it is a continuation, not a new syllable start.
            } else if (i > 0 && (s[i - 1] == TIS_MAI_HAN_AKAT || s[i - 1] == TIS_SARA_UEE))
                || (i > 1 && th_isthtone(s[i - 1]) && (s[i - 2] == TIS_MAI_HAN_AKAT || s[i - 2] == TIS_SARA_UEE))
            {
                i += 1;
            } else {
                // Normal consonant: mark as hint and advance.
                hints[i] = true;
                i += 1;
            }
        } else if s[i] == TIS_SARA_E || s[i] == TIS_SARA_AE {
            // Leading vowel SARA_E / SARA_AE.
            hints[i] = true;
            i += 2; // sara + following consonant
            if i >= len {
                break;
            }
            if s[i] == TIS_MAITAIKHU {
                // MAITAIKHU + final consonant
                i += 2;
            } else if th_isupvowel(s[i]) {
                // upper vowel (possibly + tone) + consonant
                i += 1;
                if i < len && th_isthtone(s[i]) {
                    i += 1;
                }
                i += 1;
            } else if i + 2 < len
                && ((s[i + 1] == TIS_SARA_AA && s[i + 2] == TIS_SARA_A)
                    || (s[i] != TIS_KO_KAI && s[i + 1] == TIS_MAITAIKHU && s[i + 2] != TIS_O_ANG && s[i + 2] != TIS_WO_WAEN))
            {
                i += 3;
            }
            // else: just advance past what we already consumed
        } else if th_isldvowel(s[i]) {
            // Other leading vowels (SARA_O, SARA_AI_*, etc.)
            hints[i] = true;
            i += 2; // leading vowel + following consonant
        } else if s[i] == TIS_RU || s[i] == TIS_LU {
            // RU / LU (Sanskrit loan vowel-consonants): each is its own syllable.
            hints[i] = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    hints
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string() {
        let h = brk_brkpos_hints(&[]);
        assert!(h.is_empty());
    }

    #[test]
    fn single_consonant() {
        // TIS_KO_KAI = 0xa1
        let h = brk_brkpos_hints(&[0xa1]);
        assert_eq!(h, vec![true]);
    }

    #[test]
    fn consonant_thanthakhat() {
        // KO_KAI + THANTHAKHAT (0xec) → skipped, no hints set
        let h = brk_brkpos_hints(&[0xa1, 0xec]);
        assert_eq!(h, vec![false, false]);
    }

    #[test]
    fn sara_e_pattern() {
        // SARA_E (0xe0) + KO_KAI (0xa1) = simple leading vowel pattern
        let h = brk_brkpos_hints(&[0xe0, 0xa1]);
        assert_eq!(h[0], true);
    }

    #[test]
    fn ru_lu() {
        // TIS_RU = 0xc4, TIS_LU = 0xc6
        let h = brk_brkpos_hints(&[0xc4, 0xc6]);
        assert_eq!(h, vec![true, true]);
    }
}
