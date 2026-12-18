//!
//! Provides three layers of strictness for deciding whether a new character
//! `c` is acceptable after a preceding context cell, and optionally returns a
//! corrected byte sequence that should be inserted instead.
#![allow(dead_code, unused_imports)]

use crate::cell::ThCell;
use crate::ctype::th_chlevel;
use crate::tis::*;
use crate::wtt::{wtt_io_op, WttOp};

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// Strictness level for `th_isaccept` / `th_validate_leveled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strictness {
    /// Accept everything — no checks performed.
    Passthrough = 0,
    /// Basic check: reject only WTT `Rj` operations.
    BasicCheck = 1,
    /// Strict: reject both `Rj` and `Sr` operations.
    Strict = 2,
}

/// Result of a validation: the corrected byte sequence to emit and the
/// cursor-offset adjustment (how many previously-committed bytes to delete
/// before inserting `conv`).
///
/// `offset == 0`  → just append `conv` (no deletion).
/// `offset == -1` → delete 1 previously-output byte first, then emit `conv`.
/// `offset == -2` → delete 2 previously-output bytes, etc.
#[derive(Debug, Clone, Copy)]
pub struct InpConv {
    /// Replacement bytes (NUL-terminated; at most 3 real bytes + a NUL).
    pub conv: [u8; 4],
    /// Cursor offset (≤ 0).
    pub offset: i32,
}

impl InpConv {
    /// Convenience: build an accept-without-correction response.
    #[inline]
    fn simple(c: u8) -> Self {
        InpConv { conv: [c, 0, 0, 0], offset: 0 }
    }

    /// Return the non-NUL bytes as a slice.
    pub fn bytes(&self) -> &[u8] {
        let end = self.conv.iter().position(|&b| b == 0).unwrap_or(4);
        &self.conv[..end]
    }
}

// ---------------------------------------------------------------------------
// Static corrections table
// (matches thcell.c correct_[] from libthai)
// ---------------------------------------------------------------------------

struct Correction {
    c1: u8,
    c2: u8,
    replacement: [u8; 3],
}

static CORRECTIONS: &[Correction] = &[
    // ฤ + สระอา → ฤๅ  (RU + SARA_AA → RU + LAKKHANGYAO)
    Correction { c1: TIS_RU, c2: TIS_SARA_AA, replacement: [TIS_RU, TIS_LAKKHANGYAO, 0] },
    // ฦ + สระอา → ฦๅ  (LU + SARA_AA → LU + LAKKHANGYAO)
    Correction { c1: TIS_LU, c2: TIS_SARA_AA, replacement: [TIS_LU, TIS_LAKKHANGYAO, 0] },
    // นิ + สระอา → สระอำ  (NIKHAHIT + SARA_AA → SARA_AM)
    Correction { c1: TIS_NIKHAHIT, c2: TIS_SARA_AA, replacement: [TIS_SARA_AM, 0, 0] },
];

/// Try to find a correction for the bigram (`prev_c`, `c`).
///
/// If found, fills `out` with the replacement bytes (offset = -1) and returns
/// `true`.
fn correct_(prev_c: u8, c: u8, out: &mut [u8; 4]) -> bool {
    for cor in CORRECTIONS {
        if cor.c1 == prev_c && cor.c2 == c {
            out[0] = cor.replacement[0];
            out[1] = cor.replacement[1];
            out[2] = cor.replacement[2];
            out[3] = 0;
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// th_isaccept
// ---------------------------------------------------------------------------

/// Return `true` if character `c2` is acceptable after `c1` under
/// strictness level `s`.
pub fn th_isaccept(c1: u8, c2: u8, s: Strictness) -> bool {
    match s {
        Strictness::Passthrough => true,
        Strictness::BasicCheck => wtt_io_op(c1, c2) != WttOp::Rj,
        Strictness::Strict => {
            let op = wtt_io_op(c1, c2);
            op != WttOp::Rj && op != WttOp::Sr
        }
    }
}

// ---------------------------------------------------------------------------
// th_validate_leveled
// ---------------------------------------------------------------------------

/// Validate that `c` can follow the given context `cell`, applying
/// corrections where possible, under strictness `s`.
///
/// Returns `Some(InpConv)` on success (which may include a corrective
/// replacement) or `None` if the character is rejected outright.
pub fn th_validate_leveled(context: ThCell, c: u8, s: Strictness) -> Option<InpConv> {
    // Determine effective preceding character.
    let prev_c = if context.hilo == TIS_SARA_AM {
        TIS_SARA_AM
    } else if context.top != 0 {
        context.top
    } else if context.hilo != 0 {
        context.hilo
    } else {
        context.base
    };

    // --- 1. Try a static correction ------------------------------------------
    let mut conv_buf = [0u8; 4];
    if correct_(prev_c, c, &mut conv_buf) {
        return Some(InpConv { conv: conv_buf, offset: -1 });
    }

    // --- 2. Normal accept ----------------------------------------------------
    if th_isaccept(prev_c, c, s) {
        return Some(InpConv::simple(c));
    }

    // --- 3. Try reordering / shifting based on combining level ---------------
    let level = th_chlevel(c);
    match level {
        3 | 2 => {
            // Level 3 or 2: try inserting after hilo.
            if context.hilo != 0 && th_isaccept(context.hilo, c, s) {
                let mut offset = 0i32;
                if context.top != 0 {
                    offset -= 1;
                }
                return Some(InpConv { conv: [c, 0, 0, 0], offset });
            }

            // Try inserting after base, re-appending hilo (and maybe sara_am).
            if context.base != 0 && th_isaccept(context.base, c, s) && (context.hilo != TIS_SARA_AM || th_isaccept(c, TIS_SARA_AM, s)) {
                let mut i = 0usize;
                let mut buf = [0u8; 4];
                let mut offset = 0i32;
                buf[i] = c;
                i += 1;
                if context.hilo != 0 {
                    offset -= 1;
                    if context.hilo == TIS_SARA_AM {
                        buf[i] = TIS_SARA_AM;
                        i += 1;
                    }
                }
                if context.top != 0 {
                    offset -= 1;
                }
                buf[i] = 0;
                return Some(InpConv { conv: buf, offset });
            }

            // For level 2, stop here; for level 3 fall through to the
            // -1 / 1 handler below.
            if level == 2 {
                return None;
            }
            // Fall through to level -1 / 1 logic for level 3.
            handle_hilo_level(context, c, s)
        }
        -1 | 1 => handle_hilo_level(context, c, s),
        _ => None,
    }
}

/// Shared handler for level -1 and level 1 (and level 3 fall-through):
/// try placing `c` before the current hilo/top.
fn handle_hilo_level(context: ThCell, c: u8, s: Strictness) -> Option<InpConv> {
    if context.base != 0 && th_isaccept(context.base, c, s) {
        let mut i = 0usize;
        let mut buf = [0u8; 4];
        let mut offset = 0i32;
        buf[i] = c;
        i += 1;
        if context.hilo != 0 {
            offset -= 1;
        }
        if context.top != 0 {
            offset -= 1;
            if th_isaccept(c, context.top, s) {
                buf[i] = context.top;
                i += 1;
            }
        }
        buf[i] = 0;
        return Some(InpConv { conv: buf, offset });
    }
    None
}

// ---------------------------------------------------------------------------
// th_validate (default strictness = Strict)
// ---------------------------------------------------------------------------

/// Validate using the strictest level (`Strictness::Strict`).
pub fn th_validate(context: ThCell, c: u8) -> Option<InpConv> {
    th_validate_leveled(context, c, Strictness::Strict)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_always_accepts() {
        // Every combination should be accepted in Passthrough mode.
        for c1 in [0x00u8, 0x20, 0xa1, 0xd8, 0xe0, 0xff] {
            for c2 in [0x00u8, b'A', 0xa1, 0xd4, 0xe0] {
                assert!(th_isaccept(c1, c2, Strictness::Passthrough), "Passthrough rejected 0x{c1:02x} + 0x{c2:02x}");
            }
        }
    }

    #[test]
    fn basiccheck_rejects_rj() {
        // LV (sara_e=0xe0) followed by BV1 (sara_u=0xd8): IO_OP[Lv][Bv1] = Rj.
        // BasicCheck rejects Rj operations.
        assert!(!th_isaccept(0xe0, 0xd8, Strictness::BasicCheck));
        // LV followed by FV1 is Sr, not Rj — BasicCheck accepts it.
        assert!(th_isaccept(0xe0, 0xd0, Strictness::BasicCheck));
    }

    #[test]
    fn strict_rejects_sr() {
        // NON (0x20) → FV1 (0xd0): the WTT table gives Sr for NON→FV1.
        assert!(!th_isaccept(0x20, 0xd0, Strictness::Strict));
        // But BasicCheck passes Sr:
        assert!(th_isaccept(0x20, 0xd0, Strictness::BasicCheck));
    }

    #[test]
    fn simple_consonant_accepted() {
        let ctx = ThCell { base: TIS_KO_KAI, hilo: 0, top: 0 };
        // SARA_I (above vowel, level 1) should be accepted after KO_KAI.
        let result = th_validate(ctx, TIS_SARA_I);
        assert!(result.is_some());
        let ic = result.unwrap();
        assert_eq!(ic.conv[0], TIS_SARA_I);
        assert_eq!(ic.offset, 0);
    }

    #[test]
    fn nikhahit_sara_aa_correction() {
        // NIKHAHIT (0xed) + SARA_AA (0xd2) → SARA_AM (0xd3), offset -1
        let ctx = ThCell { base: TIS_KO_KAI, hilo: TIS_NIKHAHIT, top: 0 };
        let result = th_validate_leveled(ctx, TIS_SARA_AA, Strictness::Strict);
        assert!(result.is_some());
        let ic = result.unwrap();
        assert_eq!(ic.conv[0], TIS_SARA_AM);
        assert_eq!(ic.offset, -1);
    }

    #[test]
    fn ru_sara_aa_correction() {
        let ctx = ThCell { base: TIS_RU, hilo: 0, top: 0 };
        let result = th_validate_leveled(ctx, TIS_SARA_AA, Strictness::Strict);
        assert!(result.is_some());
        let ic = result.unwrap();
        assert_eq!(ic.conv[0], TIS_RU);
        assert_eq!(ic.conv[1], TIS_LAKKHANGYAO);
        assert_eq!(ic.offset, -1);
    }
}
