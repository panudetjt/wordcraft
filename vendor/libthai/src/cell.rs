//! Cell clustering — groups TIS-620 bytes into logical "cells" (base + hilo +
//! top), mirroring thcell.c from the libthai C library.
#![allow(dead_code, unused_imports)]

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::ctype::{th_chlevel, th_isthcons, th_isthtone};
use crate::tis::*;
use crate::wtt::{wtt_io_op, WttOp};

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// A single Thai typographic cell composed of up to three stacked glyphs.
///
/// * `base`  — the base consonant (or any non-combining character)
/// * `hilo`  — a hilo-level combining mark (above/below level ±1)
/// * `top`   — an above-base mark at level 2 or 3
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThCell {
    pub base: u8,
    pub hilo: u8,
    pub top: u8,
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

/// Returns true when `c2` can compose into the same cell as `c1`, according
/// to the WTT I/O composability table (Cp operation).
#[inline]
fn is_composible(c1: u8, c2: u8) -> bool {
    wtt_io_op(c1, c2) == WttOp::Cp
}

// ---------------------------------------------------------------------------
// th_next_cell
// ---------------------------------------------------------------------------

/// Scan forward from the beginning of `s` and collect one logical cell.
///
/// Returns `(bytes_consumed, cell)`.
///
/// When `is_decomp_am` is `true`, SARA_AM (0xd3) is split: its NIKHAHIT part
/// goes into `hilo` and the SARA_AA part will be delivered as the extra byte
/// by `th_render_cell`; the cell loop uses a relaxed composibility rule to
/// allow tones to follow a base+nikhahit group.
pub fn th_next_cell(s: &[u8], is_decomp_am: bool) -> (usize, ThCell) {
    if s.is_empty() {
        return (0, ThCell::default());
    }

    let mut acell = ThCell::default();
    let mut n = 0usize;
    let mut rem = s;

    loop {
        let c = rem[0];
        let level = th_chlevel(c);
        match level {
            0 => {
                if is_decomp_am && c == TIS_SARA_AM {
                    acell.hilo = c;
                } else {
                    acell.base = c;
                }
            }
            -1 | 1 => {
                acell.hilo = c;
            }
            2 => {
                acell.top = c;
            }
            3 => {
                if acell.hilo == 0 {
                    acell.hilo = c;
                } else {
                    acell.top = c;
                }
            }
            _ => {}
        }
        rem = &rem[1..];
        n += 1;

        if rem.is_empty() {
            break;
        }

        // Decide whether the next byte continues this cell.
        let prev = s[n - 1]; // byte we just consumed
        let next = rem[0];

        let normal_compose = is_composible(prev, next);
        // Decomp-AM extension: allow tone-mark / consonant to extend a
        // base+nikhahit group even when the nikhahit came from SARA_AM.
        let decomp_am_extend = is_decomp_am && next == TIS_SARA_AM && th_isthcons(acell.base) && acell.hilo == 0;

        if !normal_compose && !decomp_am_extend {
            break;
        }
    }

    (n, acell)
}

// ---------------------------------------------------------------------------
// th_prev_cell
// ---------------------------------------------------------------------------

/// Scan *backward* from `s[..pos]` and collect one logical cell.
///
/// Returns `(bytes_consumed, cell)` where bytes_consumed is the number of
/// bytes that belong to the cell (the cell occupies `s[pos-n..pos]`).
pub fn th_prev_cell(s: &[u8], pos: usize, is_decomp_am: bool) -> (usize, ThCell) {
    if pos == 0 {
        return (0, ThCell::default());
    }

    let mut acell = ThCell::default();
    let mut n = 0usize;
    let mut cur = pos;

    loop {
        let c = s[cur - 1];
        let level = th_chlevel(c);
        match level {
            0 => {
                if is_decomp_am && c == TIS_SARA_AM {
                    acell.hilo = c;
                } else {
                    acell.base = c;
                }
            }
            1 => {
                // If hilo is already set at level-3, demote it to top first.
                if acell.hilo != 0 && th_chlevel(acell.hilo) == 3 {
                    acell.top = acell.hilo;
                }
                acell.hilo = c;
            }
            -1 => {
                acell.hilo = c;
            }
            2 => {
                acell.top = c;
            }
            3 => {
                if acell.hilo == 0 {
                    acell.hilo = c;
                } else {
                    acell.top = c;
                }
            }
            _ => {}
        }
        n += 1;
        cur -= 1;

        if cur == 0 {
            break;
        }

        let prev_c = s[cur - 1]; // candidate to prepend
        let this_c = s[cur]; // leftmost byte already in cell

        let normal_compose = is_composible(prev_c, this_c);
        // Decomp-AM backward extension: allow consonant or tone-mark to
        // extend when hilo is SARA_AM and base not yet set.
        // Mirrors the C condition:
        //   acell.hilo == TIS_SARA_AM && !acell.base &&
        //   ((!acell.top && th_isthtone(s[pos-1])) || th_isthcons(s[pos-1]))
        let decomp_am_extend =
            is_decomp_am && acell.hilo == TIS_SARA_AM && acell.base == 0 && ((acell.top == 0 && th_isthtone(prev_c)) || th_isthcons(prev_c));

        if !normal_compose && !decomp_am_extend {
            break;
        }
    }

    (n, acell)
}

// ---------------------------------------------------------------------------
// th_make_cells
// ---------------------------------------------------------------------------

/// Segment all of `s` into a `Vec<ThCell>`.
pub fn th_make_cells(s: &[u8], is_decomp_am: bool) -> Vec<ThCell> {
    let mut cells = Vec::new();
    let mut offset = 0usize;
    while offset < s.len() {
        let (n, cell) = th_next_cell(&s[offset..], is_decomp_am);
        if n == 0 {
            break; // safety: should not happen on well-formed input
        }
        cells.push(cell);
        offset += n;
    }
    cells
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_consonant() {
        // A lone KO_KAI (0xa1) should produce a 1-byte cell with base=0xa1.
        let (n, cell) = th_next_cell(&[TIS_KO_KAI], false);
        assert_eq!(n, 1);
        assert_eq!(cell, ThCell { base: TIS_KO_KAI, hilo: 0, top: 0 });
    }

    #[test]
    fn consonant_with_above_vowel() {
        // KO_KAI + SARA_I (0xa1 0xd4) → base=0xa1, hilo=0xd4
        let (n, cell) = th_next_cell(&[TIS_KO_KAI, TIS_SARA_I], false);
        assert_eq!(n, 2);
        assert_eq!(cell.base, TIS_KO_KAI);
        assert_eq!(cell.hilo, TIS_SARA_I);
        assert_eq!(cell.top, 0);
    }

    #[test]
    fn consonant_with_below_vowel() {
        // KO_KAI + SARA_U (0xa1 0xd8) → Cp, single cell
        let (n, cell) = th_next_cell(&[TIS_KO_KAI, TIS_SARA_U], false);
        assert_eq!(n, 2);
        assert_eq!(cell.base, TIS_KO_KAI);
        assert_eq!(cell.hilo, TIS_SARA_U);
    }

    #[test]
    fn two_consonants_separate_cells() {
        // KO_KAI KHO_KHAI: second consonant starts new cell (Ac, not Cp).
        let cells = th_make_cells(&[TIS_KO_KAI, TIS_KHO_KHAI], false);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].base, TIS_KO_KAI);
        assert_eq!(cells[1].base, TIS_KHO_KHAI);
    }

    #[test]
    fn prev_cell_single_consonant() {
        let s = [TIS_KO_KAI];
        let (n, cell) = th_prev_cell(&s, 1, false);
        assert_eq!(n, 1);
        assert_eq!(cell, ThCell { base: TIS_KO_KAI, hilo: 0, top: 0 });
    }

    #[test]
    fn prev_cell_at_zero_returns_default() {
        let s = [TIS_KO_KAI];
        let (n, cell) = th_prev_cell(&s, 0, false);
        assert_eq!(n, 0);
        assert_eq!(cell, ThCell::default());
    }

    #[test]
    fn make_cells_ascii() {
        // ASCII bytes each form their own cell.
        let cells = th_make_cells(b"AB", false);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].base, b'A');
        assert_eq!(cells[1].base, b'B');
    }
}
