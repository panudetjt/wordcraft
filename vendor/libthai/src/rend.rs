//! Rendering — convert logical ThCell sequences into glyph byte sequences,
//!
//! Three output modes are supported:
//!   * `GlyphSet::Tis`  — plain TIS-620 ordering (no shape substitution)
//!   * `GlyphSet::Mac`  — Mac Thai font shape table
//!   * `GlyphSet::Win`  — Windows Thai (Browallia/Cordia…) shape table
#![allow(dead_code, unused_imports)]

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::cell::{th_make_cells, ThCell};
use crate::ctype::{th_chlevel, th_isovershootcons, th_isundershootcons, th_isundersplitcons, th_isupvowel};
use crate::tis::*;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Blank base-glyph placeholder (TH_BLANK_BASE_GLYPH in C).
const TH_BLANK_BASE_GLYPH: u8 = 0xdd;

// ---------------------------------------------------------------------------
// Shape tables
// ---------------------------------------------------------------------------

/// A shape substitution table for a particular Thai font encoding.
///
/// Fields map directly to the C struct `ThaiShapeTable` in thrend.c:
/// ```text
/// ShiftDown_TONE_AD[8]      index = c - TIS_MAITAIKHU (0xe7)
/// ShiftDownLeft_TONE_AD[8]  index = c - TIS_MAITAIKHU
/// ShiftLeft_TONE_AD[8]      index = c - TIS_MAITAIKHU
/// ShiftLeft_AV[7]           index = c - TIS_MAI_HAN_AKAT (0xd1)
/// ShiftDown_BV_BD[3]        index = c - TIS_SARA_U (0xd8)
/// TailCutCons[4]            index = c - TIS_YO_YING (0xad)
/// ```
#[derive(Debug, Clone, Copy)]
struct ThaiShapeTable {
    shift_down_tone_ad: [u8; 8], // indices 0xe7-0xee
    shift_down_left_tone_ad: [u8; 8],
    shift_left_tone_ad: [u8; 8],
    shift_left_av: [u8; 7],    // indices 0xd1-0xd7
    shift_down_bv_bd: [u8; 3], // indices 0xd8-0xda
    tail_cut_cons: [u8; 4],    // indices 0xad-0xb0
}

impl ThaiShapeTable {
    fn shiftdown_tone_ad(&self, c: u8) -> u8 {
        self.shift_down_tone_ad[(c - TIS_MAITAIKHU) as usize]
    }
    fn shiftdownleft_tone_ad(&self, c: u8) -> u8 {
        self.shift_down_left_tone_ad[(c - TIS_MAITAIKHU) as usize]
    }
    fn shiftleft_tone_ad(&self, c: u8) -> u8 {
        self.shift_left_tone_ad[(c - TIS_MAITAIKHU) as usize]
    }
    fn shiftleft_av(&self, c: u8) -> u8 {
        self.shift_left_av[(c - TIS_MAI_HAN_AKAT) as usize]
    }
    fn shiftdown_bv_bd(&self, c: u8) -> u8 {
        self.shift_down_bv_bd[(c - TIS_SARA_U) as usize]
    }
    fn tailcut_cons(&self, c: u8) -> u8 {
        self.tail_cut_cons[(c - TIS_YO_YING) as usize]
    }
}

/// Mac Thai shape table (from thrend.c `Mac_shape_table_`).
static MAC_SHAPE: ThaiShapeTable = ThaiShapeTable {
    // ShiftDown_TONE_AD[8]: indices for 0xe7..0xee
    shift_down_tone_ad: [0xE7, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0xED, 0xEE],
    // ShiftDownLeft_TONE_AD[8]
    shift_down_left_tone_ad: [0x93, 0x83, 0x84, 0x85, 0x86, 0x87, 0x8F, 0xEE],
    // ShiftLeft_TONE_AD[8]
    shift_left_tone_ad: [0x93, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x8F, 0xEE],
    // ShiftLeft_AV[7]: 0xd1..0xd7
    shift_left_av: [0x92, 0x00, 0x00, 0x94, 0x95, 0x96, 0x97],
    // ShiftDown_BV_BD[3]: 0xd8..0xda
    shift_down_bv_bd: [0xFC, 0xFD, 0xFE],
    // TailCutCons[4]: 0xad..0xb0
    tail_cut_cons: [0x90, 0x00, 0x00, 0x80],
};

/// Windows Thai shape table (from thrend.c `Win_shape_table_`).
static WIN_SHAPE: ThaiShapeTable = ThaiShapeTable {
    shift_down_tone_ad: [0xE7, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0xED, 0xEE],
    shift_down_left_tone_ad: [0x9A, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x99, 0xEE],
    shift_left_tone_ad: [0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0x99, 0xEE],
    shift_left_av: [0x98, 0x00, 0x00, 0x81, 0x82, 0x83, 0x84],
    shift_down_bv_bd: [0xFC, 0xFD, 0xFE],
    tail_cut_cons: [0x90, 0x00, 0x00, 0x80],
};

// ---------------------------------------------------------------------------
// Public API types
// ---------------------------------------------------------------------------

/// Which glyph-encoding to use when rendering a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphSet {
    /// Plain TIS-620 — no shape substitution.
    Tis,
    /// Windows Thai font encoding (Browallia, Cordia, etc.).
    Win,
    /// Mac Thai font encoding.
    Mac,
}

// ---------------------------------------------------------------------------
// Core render helpers
// ---------------------------------------------------------------------------

/// Render a single cell as TIS-620 (no shape substitution).
fn render_cell_tis(cell: ThCell, decomp_am: bool, out: &mut Vec<u8>) {
    // Base glyph.
    out.push(if cell.base != 0 { cell.base } else { TH_BLANK_BASE_GLYPH });

    // Hilo glyph.
    if cell.hilo != 0 {
        if cell.hilo != TIS_SARA_AM {
            out.push(cell.hilo);
        } else if decomp_am {
            out.push(TIS_NIKHAHIT);
        }
        // else: SARA_AM not decomposed → will be output below
    }

    // Top glyph.
    if cell.top != 0 {
        out.push(cell.top);
    }

    // Extra sara_am tail.
    if cell.hilo == TIS_SARA_AM {
        out.push(if decomp_am { TIS_SARA_AA } else { TIS_SARA_AM });
    }
}

/// Render a single cell applying shape substitution from `tbl`.
fn render_cell_shaped(cell: ThCell, decomp_am: bool, tbl: &ThaiShapeTable, out: &mut Vec<u8>) {
    // --- Base glyph --------------------------------------------------------
    let base_glyph = if th_isundersplitcons(cell.base) && th_chlevel(cell.hilo) < 0 { tbl.tailcut_cons(cell.base) } else { cell.base };
    out.push(if base_glyph != 0 { base_glyph } else { TH_BLANK_BASE_GLYPH });

    // --- Hilo glyph --------------------------------------------------------
    if cell.hilo != 0 {
        // Determine the raw hilo character to shape.
        let raw_hilo = if cell.hilo != TIS_SARA_AM {
            cell.hilo
        } else if decomp_am {
            TIS_NIKHAHIT
        } else {
            0 // SARA_AM non-decomposed: skip hilo slot (will be appended later)
        };

        if raw_hilo != 0 {
            let shaped = if th_isovershootcons(cell.base) && th_chlevel(raw_hilo) > 0 {
                // Overshoot base: shift the above-mark left.
                if th_isupvowel(raw_hilo) {
                    tbl.shiftleft_av(raw_hilo)
                } else {
                    tbl.shiftleft_tone_ad(raw_hilo)
                }
            } else if th_isundershootcons(cell.base) && th_chlevel(raw_hilo) < 0 {
                // Undershoot base: shift the below-mark down.
                tbl.shiftdown_bv_bd(raw_hilo)
            } else {
                raw_hilo
            };
            if shaped != 0 {
                out.push(shaped);
            }
        }
    }

    // --- Top glyph ---------------------------------------------------------
    if cell.top != 0 {
        let hilo_is_up_vowel = th_isupvowel(cell.hilo) || (decomp_am && cell.hilo == TIS_SARA_AM);

        let shaped_top = if hilo_is_up_vowel {
            // Hilo occupies the above-base slot → tone goes even higher.
            if th_isovershootcons(cell.base) {
                tbl.shiftleft_tone_ad(cell.top)
            } else {
                cell.top // no shift needed
            }
        } else {
            // No above-vowel: tone sits at standard above-base position.
            if th_isovershootcons(cell.base) {
                tbl.shiftdownleft_tone_ad(cell.top)
            } else {
                tbl.shiftdown_tone_ad(cell.top)
            }
        };
        if shaped_top != 0 {
            out.push(shaped_top);
        }
    }

    // --- Sara AM tail -------------------------------------------------------
    if cell.hilo == TIS_SARA_AM {
        out.push(if decomp_am { TIS_SARA_AA } else { TIS_SARA_AM });
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Render a single `ThCell` to a byte sequence.
///
/// Returns at most 4 bytes (base + hilo + top + possible sara_am extension).
pub fn th_render_cell(cell: ThCell, decomp_am: bool, glyph_set: GlyphSet) -> Vec<u8> {
    let mut out = Vec::with_capacity(4);
    match glyph_set {
        GlyphSet::Tis => render_cell_tis(cell, decomp_am, &mut out),
        GlyphSet::Win => render_cell_shaped(cell, decomp_am, &WIN_SHAPE, &mut out),
        GlyphSet::Mac => render_cell_shaped(cell, decomp_am, &MAC_SHAPE, &mut out),
    }
    out
}

/// Render a complete TIS-620 byte string to a glyph byte sequence.
///
/// First segments `s` into cells via `th_make_cells`, then renders each cell.
pub fn th_render_text(s: &[u8], decomp_am: bool, glyph_set: GlyphSet) -> Vec<u8> {
    let cells = th_make_cells(s, decomp_am);
    let mut out = Vec::with_capacity(s.len() + 4);
    for cell in cells {
        match glyph_set {
            GlyphSet::Tis => render_cell_tis(cell, decomp_am, &mut out),
            GlyphSet::Win => render_cell_shaped(cell, decomp_am, &WIN_SHAPE, &mut out),
            GlyphSet::Mac => render_cell_shaped(cell, decomp_am, &MAC_SHAPE, &mut out),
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

    fn cell(base: u8, hilo: u8, top: u8) -> ThCell {
        ThCell { base, hilo, top }
    }

    // --- TIS rendering ---

    #[test]
    fn tis_simple_consonant() {
        let out = th_render_cell(cell(TIS_KO_KAI, 0, 0), false, GlyphSet::Tis);
        assert_eq!(out, &[TIS_KO_KAI]);
    }

    #[test]
    fn tis_blank_base_uses_placeholder() {
        let out = th_render_cell(cell(0, 0, 0), false, GlyphSet::Tis);
        assert_eq!(out[0], TH_BLANK_BASE_GLYPH);
    }

    #[test]
    fn tis_consonant_with_above_vowel_and_tone() {
        // base + SARA_I + MAI_EK → three bytes in order
        let out = th_render_cell(cell(TIS_KO_KAI, TIS_SARA_I, TIS_MAI_EK), false, GlyphSet::Tis);
        assert_eq!(out, &[TIS_KO_KAI, TIS_SARA_I, TIS_MAI_EK]);
    }

    #[test]
    fn tis_sara_am_not_decomposed() {
        // SARA_AM non-decomposed: base, then SARA_AM (hilo output skipped, appended at end)
        let out = th_render_cell(cell(TIS_KO_KAI, TIS_SARA_AM, 0), false, GlyphSet::Tis);
        // hilo == SARA_AM and decomp=false → hilo slot skipped, then sara_am appended
        assert_eq!(out, &[TIS_KO_KAI, TIS_SARA_AM]);
    }

    #[test]
    fn tis_sara_am_decomposed() {
        // SARA_AM decomposed: base + NIKHAHIT + SARA_AA
        let out = th_render_cell(cell(TIS_KO_KAI, TIS_SARA_AM, 0), true, GlyphSet::Tis);
        assert_eq!(out, &[TIS_KO_KAI, TIS_NIKHAHIT, TIS_SARA_AA]);
    }

    // --- Win shape rendering ---

    #[test]
    fn win_overshoot_above_vowel_shifted() {
        // PO_PLA (0xbb) is overshoot; SARA_I (0xd4) is an above vowel at level 1.
        // shiftleft_av(0xd4) = WIN_SHAPE.shift_left_av[0xd4 - 0xd1] = shift_left_av[3] = 0x81
        let out = th_render_cell(cell(TIS_PO_PLA, TIS_SARA_I, 0), false, GlyphSet::Win);
        assert_eq!(out[0], TIS_PO_PLA);
        assert_eq!(out[1], WIN_SHAPE.shiftleft_av(TIS_SARA_I));
    }

    #[test]
    fn win_simple_consonant_unchanged() {
        // A base-only cell on a non-overshoot consonant should pass through.
        let out = th_render_cell(cell(TIS_KO_KAI, 0, 0), false, GlyphSet::Win);
        assert_eq!(out, &[TIS_KO_KAI]);
    }

    // --- Mac shape rendering ---

    #[test]
    fn mac_undershoot_below_vowel_shifted() {
        // DO_CHADA (0xae) is undershoot; SARA_U (0xd8) is a below vowel (level -1).
        // shiftdown_bv_bd(0xd8) = MAC_SHAPE.shift_down_bv_bd[0] = 0xFC
        let out = th_render_cell(cell(TIS_DO_CHADA, TIS_SARA_U, 0), false, GlyphSet::Mac);
        assert_eq!(out[0], TIS_DO_CHADA);
        assert_eq!(out[1], MAC_SHAPE.shiftdown_bv_bd(TIS_SARA_U));
    }

    // --- th_render_text ---

    #[test]
    fn render_text_ascii() {
        // ASCII bytes each form their own cell; TIS rendering just passes them.
        let out = th_render_text(b"AB", false, GlyphSet::Tis);
        assert_eq!(out, b"AB");
    }

    #[test]
    fn render_text_two_consonants() {
        let out = th_render_text(&[TIS_KO_KAI, TIS_KHO_KHAI], false, GlyphSet::Tis);
        assert_eq!(out, &[TIS_KO_KAI, TIS_KHO_KHAI]);
    }
}
