//! String normalization — reorder combining marks into canonical cell order.
#![allow(dead_code, unused_imports)]

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};

use crate::ctype::th_chlevel;

// ---------------------------------------------------------------------------
// th_normalize
// ---------------------------------------------------------------------------

/// Normalize a TIS-620 byte string so that combining marks appear in
/// canonical order: base → low/hilo → top.
///
///
/// * Level  0 characters flush the pending cell and start a new one.
/// * Level -1 characters go into `low`.
/// * Level  1 characters go into `up` (demoting a previous level-3 `up` to
///   `top` first).
/// * Level  2 characters go into `top`.
/// * Level  3 characters fill `up` first, then `top`.
///
/// Output order per cell: `middle` → `low` (or `up` if no `low`) → `top`.
pub fn th_normalize(src: &[u8]) -> Vec<u8> {
    let mut dest: Vec<u8> = Vec::with_capacity(src.len() + 4);

    let mut top: u8 = 0;
    let mut up: u8 = 0;
    let mut middle: u8 = 0;
    let mut low: u8 = 0;

    for &c in src {
        let level = th_chlevel(c);
        match level {
            0 => {
                // Flush previous cell.
                if middle != 0 {
                    dest.push(middle);
                    if low != 0 {
                        dest.push(low);
                    } else if up != 0 {
                        dest.push(up);
                    }
                    if top != 0 {
                        dest.push(top);
                    }
                }
                top = 0;
                up = 0;
                low = 0;
                middle = c;
            }
            -1 => {
                low = c;
            }
            1 => {
                // If `up` is already a level-3 mark, push it to `top`.
                if up != 0 && th_chlevel(up) == 3 {
                    top = up;
                }
                up = c;
            }
            2 => {
                top = c;
            }
            3 => {
                if up == 0 {
                    up = c;
                } else {
                    top = c;
                }
            }
            _ => {
                // Unexpected level — treat as base.
                middle = c;
            }
        }
    }

    // Flush the last pending cell.
    if middle != 0 {
        dest.push(middle);
        if low != 0 {
            dest.push(low);
        } else if up != 0 {
            dest.push(up);
        }
        if top != 0 {
            dest.push(top);
        }
    }

    dest
}

// ---------------------------------------------------------------------------
// th_wnormalize
// ---------------------------------------------------------------------------

/// Normalize a UTF-8 string where Thai substrings (which happen to be
/// byte-identical to TIS-620 when in the Thai Unicode block mapped to
/// TIS-620) are normalized in place and non-Thai bytes are passed through
/// unchanged.
///
/// Because true TIS-620 ↔ Unicode conversion is outside this crate's current
/// scope, this function operates in a simplified mode: it passes every byte
/// through `th_normalize`, treating each byte value as its TIS-620 equivalent.
/// Non-Thai ASCII bytes have level 0 and act as cell boundaries, so they are
/// preserved correctly.
pub fn th_wnormalize(src: &str) -> String {
    let normalized = th_normalize(src.as_bytes());
    // The normalized bytes are still TIS-620 / ASCII; re-interpret as a
    // lossy UTF-8 string for the return value.  In practice callers that
    // deal with true Unicode should convert to TIS-620 first.
    String::from_utf8_lossy(&normalized).into_owned()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tis::*;

    #[test]
    fn single_consonant_unchanged() {
        let src = [TIS_KO_KAI];
        let out = th_normalize(&src);
        assert_eq!(out, &[TIS_KO_KAI]);
    }

    #[test]
    fn consonant_with_above_vowel_unchanged() {
        // KO_KAI + SARA_I is already in canonical order.
        let src = [TIS_KO_KAI, TIS_SARA_I];
        let out = th_normalize(&src);
        assert_eq!(out, &[TIS_KO_KAI, TIS_SARA_I]);
    }

    #[test]
    fn reorder_tone_before_above_vowel() {
        // A mis-ordered cell: base + tone + above-vowel.
        // Level of MAI_EK = 2, level of SARA_I = 1.
        // After normalization: base → up(SARA_I) → top(MAI_EK).
        let src = [TIS_KO_KAI, TIS_MAI_EK, TIS_SARA_I];
        let out = th_normalize(&src);
        // middle=KO_KAI; seeing MAI_EK (level 2) → top=MAI_EK;
        // seeing SARA_I (level 1) → up=SARA_I (no existing level-3 up to demote).
        // flush: KO_KAI + up(SARA_I) + top(MAI_EK) = [0xa1, 0xd4, 0xe8]
        assert_eq!(out[0], TIS_KO_KAI);
        assert_eq!(out[1], TIS_SARA_I);
        assert_eq!(out[2], TIS_MAI_EK);
    }

    #[test]
    fn two_base_chars_separate() {
        let src = [TIS_KO_KAI, TIS_KHO_KHAI];
        let out = th_normalize(&src);
        assert_eq!(out, &[TIS_KO_KAI, TIS_KHO_KHAI]);
    }

    #[test]
    fn ascii_passthrough() {
        let src = b"hello";
        let out = th_normalize(src);
        assert_eq!(out, b"hello");
    }

    #[test]
    fn empty_input() {
        assert!(th_normalize(&[]).is_empty());
    }

    #[test]
    fn below_vowel_in_low_slot() {
        // base + SARA_U (below, level -1): output order base, then sara_u.
        let src = [TIS_KO_KAI, TIS_SARA_U];
        let out = th_normalize(&src);
        assert_eq!(out, &[TIS_KO_KAI, TIS_SARA_U]);
    }
}
