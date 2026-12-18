//!
//! Implements a 4-level Unicode-style collation algorithm:
//!   Level 0 — primary (consonant / vowel identity), with leading-vowel swap
//!   Level 1 — secondary (Thai digit vs. Latin)
//!   Level 2 — tertiary (punctuation / symbol identity)
//!   Level 3 — quaternary (case: upper / lower / ext)
#![allow(dead_code, unused_imports)]

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::ctype::th_isldvowel;

// ---------------------------------------------------------------------------
// Weight constants
// ---------------------------------------------------------------------------

const IGNORE: u8 = 0;

// Level-0 (primary) weights — start at 4 so 0 can mean IGNORE.
const TOT_LEVELS: u8 = 4;

const L1_08: u8 = 4;
const L1_18: u8 = 5;
const L1_28: u8 = 6;
const L1_38: u8 = 7;
const L1_48: u8 = 8;
const L1_58: u8 = 9;
const L1_68: u8 = 10;
const L1_78: u8 = 11;
const L1_88: u8 = 12;
const L1_98: u8 = 13;
const L1_A8: u8 = 14;
const L1_B8: u8 = 15;
const L1_C8: u8 = 16;
const L1_D8: u8 = 17;
const L1_E8: u8 = 18;
const L1_F8: u8 = 19;
const L1_G8: u8 = 20;
const L1_H8: u8 = 21;
const L1_I8: u8 = 22;
const L1_J8: u8 = 23;
const L1_K8: u8 = 24;
const L1_L8: u8 = 25;
const L1_M8: u8 = 26;
const L1_N8: u8 = 27;
const L1_O8: u8 = 28;
const L1_P8: u8 = 29;
const L1_Q8: u8 = 30;
const L1_R8: u8 = 31;
const L1_S8: u8 = 32;
const L1_T8: u8 = 33;
const L1_U8: u8 = 34;
const L1_V8: u8 = 35;
const L1_W8: u8 = 36;
const L1_X8: u8 = 37;
const L1_Y8: u8 = 38;
const L1_Z8: u8 = 39;

const L1_KO_KAI: u8 = 40;
const L1_KHO_KHAI: u8 = 41;
const L1_KHO_KHUAT: u8 = 42;
const L1_KHO_KHWAI: u8 = 43;
const L1_KHO_KHON: u8 = 44;
const L1_KHO_RAKHANG: u8 = 45;
const L1_NGO_NGU: u8 = 46;
const L1_CHO_CHAN: u8 = 47;
const L1_CHO_CHING: u8 = 48;
const L1_CHO_CHANG: u8 = 49;
const L1_SO_SO: u8 = 50;
const L1_CHO_CHOE: u8 = 51;
const L1_YO_YING: u8 = 52;
const L1_DO_CHADA: u8 = 53;
const L1_TO_PATAK: u8 = 54;
const L1_THO_THAN: u8 = 55;
const L1_THO_NANGMONTHO: u8 = 56;
const L1_THO_PHUTHAO: u8 = 57;
const L1_NO_NEN: u8 = 58;
const L1_DO_DEK: u8 = 59;
const L1_TO_TAO: u8 = 60;
const L1_THO_THUNG: u8 = 61;
const L1_THO_THAHAN: u8 = 62;
const L1_THO_THONG: u8 = 63;
const L1_NO_NU: u8 = 64;
const L1_BO_BAIMAI: u8 = 65;
const L1_PO_PLA: u8 = 66;
const L1_PHO_PHUNG: u8 = 67;
const L1_FO_FA: u8 = 68;
const L1_PHO_PHAN: u8 = 69;
const L1_FO_FAN: u8 = 70;
const L1_PHO_SAMPHAO: u8 = 71;
const L1_MO_MA: u8 = 72;
const L1_YO_YAK: u8 = 73;
const L1_RO_RUA: u8 = 74;
const L1_RU: u8 = 75;
const L1_LO_LING: u8 = 76;
const L1_LU: u8 = 77;
const L1_WO_WAEN: u8 = 78;
const L1_SO_SALA: u8 = 79;
const L1_SO_RUSI: u8 = 80;
const L1_SO_SUA: u8 = 81;
const L1_HO_HIP: u8 = 82;
const L1_LO_CHULA: u8 = 83;
const L1_O_ANG: u8 = 84;
const L1_HO_NOKHUK: u8 = 85;
const L1_NKHIT: u8 = 86;
const L1_SARA_A: u8 = 87;
const L1_MAI_HAN_AKAT: u8 = 88;
const L1_SARA_AA: u8 = 89;
const L1_SARA_AM: u8 = 90;
const L1_SARA_I: u8 = 91;
const L1_SARA_II: u8 = 92;
const L1_SARA_UE: u8 = 93;
const L1_SARA_UEE: u8 = 94;
const L1_SARA_U: u8 = 95;
const L1_SARA_UU: u8 = 96;
const L1_SARA_E: u8 = 97;
const L1_SARA_AE: u8 = 98;
const L1_SARA_O: u8 = 99;
const L1_SARA_AI_MAIMUAN: u8 = 100;
const L1_SARA_AI_MAIMALAI: u8 = 101;

// Level-1 (secondary) weights.
const L2_BLANK: u8 = 4;
const L2_THAII: u8 = 5;
const L2_YAMAK: u8 = 6;
const L2_PINTU: u8 = 7;
const L2_GARAN: u8 = 8;
const L2_TYKHU: u8 = 9;
const L2_TONE1: u8 = 10;
const L2_TONE2: u8 = 11;
const L2_TONE3: u8 = 12;
const L2_TONE4: u8 = 13;

// Level-2 (tertiary) weights.
const L3_BLANK: u8 = 4;
const L3_SPACE: u8 = 5;
const L3_NB_SACE: u8 = 6;
const L3_LOW_LINE: u8 = 7;
const L3_HYPHEN: u8 = 8;
const L3_COMMA: u8 = 9;
const L3_SEMICOLON: u8 = 10;
const L3_COLON: u8 = 11;
const L3_EXCLAMATION: u8 = 12;
const L3_QUESTION: u8 = 13;
const L3_SOLIDUS: u8 = 14;
const L3_FULL_STOP: u8 = 15;
const L3_PAIYAN_NOI: u8 = 16;
const L3_MAI_YAMOK: u8 = 17;
const L3_GRAVE: u8 = 18;
const L3_CIRCUMFLEX: u8 = 19;
const L3_TILDE: u8 = 20;
const L3_APOSTROPHE: u8 = 21;
const L3_QUOTATION: u8 = 22;
const L3_L_PARANTHESIS: u8 = 23;
const L3_L_BRACKET: u8 = 24;
const L3_L_BRACE: u8 = 25;
const L3_R_BRACE: u8 = 26;
const L3_R_BRACKET: u8 = 27;
const L3_R_PARENTHESIS: u8 = 28;
const L3_AT: u8 = 29;
const L3_BAHT: u8 = 30;
const L3_DOLLAR: u8 = 31;
const L3_FONGMAN: u8 = 32;
const L3_ANGKHANKHU: u8 = 33;
const L3_KHOMUT: u8 = 34;
const L3_ASTERISK: u8 = 35;
const L3_BK_SOLIDUS: u8 = 36;
const L3_AMPERSAND: u8 = 37;
const L3_NUMBER: u8 = 38;
const L3_PERCENT: u8 = 39;
const L3_PLUS: u8 = 40;
const L3_LESS_THAN: u8 = 41;
const L3_EQUAL: u8 = 42;
const L3_GREATER_THAN: u8 = 43;
const L3_V_LINE: u8 = 44;

// Level-3 (quaternary) weights.
const L4_BLK: u8 = 4;
const L4_MIN: u8 = 5;
const L4_CAP: u8 = 6;
const L4_EXT: u8 = 7;

// ---------------------------------------------------------------------------
// Weight table  [256][4]
// ---------------------------------------------------------------------------

/// One entry in the collation weight table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CWeight(pub u8, pub u8, pub u8, pub u8);

/// Return the collation weight for byte `c` at level `level` (0–3).
#[inline]
pub fn weight(c: u8, level: usize) -> u8 {
    let w = CWEIGHT[c as usize];
    match level {
        0 => w.0,
        1 => w.1,
        2 => w.2,
        3 => w.3,
        _ => IGNORE,
    }
}

// Helper: map an ASCII letter byte to its L0 collation weight.
// 'A'=0x41..'Z'=0x5a and 'a'=0x61..'z'=0x7a map to the same L1 weights
// L1_A8..L1_Z8 (14..39).
const fn l1_alpha(c: u8) -> u8 {
    let base = if c >= 0x61 { c - 0x61 } else { c - 0x41 };
    L1_A8 + base
}

/// 256-entry collation weight table (cweight.c).
/// Columns: (L0_primary, L1_secondary, L2_tertiary, L3_quaternary).
pub const CWEIGHT: [CWeight; 256] = {
    let mut t = [CWeight(IGNORE, IGNORE, IGNORE, IGNORE); 256];

    // 0x20 SPACE
    t[0x20] = CWeight(IGNORE, IGNORE, L3_SPACE, IGNORE);
    // 0x21 !
    t[0x21] = CWeight(IGNORE, IGNORE, L3_EXCLAMATION, IGNORE);
    // 0x22 "
    t[0x22] = CWeight(IGNORE, IGNORE, L3_QUOTATION, IGNORE);
    // 0x23 #
    t[0x23] = CWeight(IGNORE, IGNORE, L3_NUMBER, IGNORE);
    // 0x24 $
    t[0x24] = CWeight(IGNORE, IGNORE, L3_DOLLAR, IGNORE);
    // 0x25 %
    t[0x25] = CWeight(IGNORE, IGNORE, L3_PERCENT, IGNORE);
    // 0x26 &
    t[0x26] = CWeight(IGNORE, IGNORE, L3_AMPERSAND, IGNORE);
    // 0x27 '
    t[0x27] = CWeight(IGNORE, IGNORE, L3_APOSTROPHE, IGNORE);
    // 0x28 (
    t[0x28] = CWeight(IGNORE, IGNORE, L3_L_PARANTHESIS, IGNORE);
    // 0x29 )
    t[0x29] = CWeight(IGNORE, IGNORE, L3_R_PARENTHESIS, IGNORE);
    // 0x2a *
    t[0x2a] = CWeight(IGNORE, IGNORE, L3_ASTERISK, IGNORE);
    // 0x2b +
    t[0x2b] = CWeight(IGNORE, IGNORE, L3_PLUS, IGNORE);
    // 0x2c ,
    t[0x2c] = CWeight(IGNORE, IGNORE, L3_COMMA, IGNORE);
    // 0x2d -
    t[0x2d] = CWeight(IGNORE, IGNORE, L3_HYPHEN, IGNORE);
    // 0x2e .
    t[0x2e] = CWeight(IGNORE, IGNORE, L3_FULL_STOP, IGNORE);
    // 0x2f /
    t[0x2f] = CWeight(IGNORE, IGNORE, L3_SOLIDUS, IGNORE);

    // 0x30-0x39 ASCII digits 0-9 → L1_08..L1_98
    t[0x30] = CWeight(L1_08, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x31] = CWeight(L1_18, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x32] = CWeight(L1_28, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x33] = CWeight(L1_38, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x34] = CWeight(L1_48, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x35] = CWeight(L1_58, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x36] = CWeight(L1_68, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x37] = CWeight(L1_78, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x38] = CWeight(L1_88, L2_BLANK, L3_BLANK, L4_BLK);
    t[0x39] = CWeight(L1_98, L2_BLANK, L3_BLANK, L4_BLK);

    // 0x3a-0x40 punctuation
    t[0x3a] = CWeight(IGNORE, IGNORE, L3_COLON, IGNORE);
    t[0x3b] = CWeight(IGNORE, IGNORE, L3_SEMICOLON, IGNORE);
    t[0x3c] = CWeight(IGNORE, IGNORE, L3_LESS_THAN, IGNORE);
    t[0x3d] = CWeight(IGNORE, IGNORE, L3_EQUAL, IGNORE);
    t[0x3e] = CWeight(IGNORE, IGNORE, L3_GREATER_THAN, IGNORE);
    t[0x3f] = CWeight(IGNORE, IGNORE, L3_QUESTION, IGNORE);
    t[0x40] = CWeight(IGNORE, IGNORE, L3_AT, IGNORE);

    // 0x41-0x5a  A-Z (uppercase)
    t[0x41] = CWeight(l1_alpha(0x41), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x42] = CWeight(l1_alpha(0x42), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x43] = CWeight(l1_alpha(0x43), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x44] = CWeight(l1_alpha(0x44), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x45] = CWeight(l1_alpha(0x45), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x46] = CWeight(l1_alpha(0x46), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x47] = CWeight(l1_alpha(0x47), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x48] = CWeight(l1_alpha(0x48), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x49] = CWeight(l1_alpha(0x49), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4a] = CWeight(l1_alpha(0x4a), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4b] = CWeight(l1_alpha(0x4b), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4c] = CWeight(l1_alpha(0x4c), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4d] = CWeight(l1_alpha(0x4d), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4e] = CWeight(l1_alpha(0x4e), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x4f] = CWeight(l1_alpha(0x4f), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x50] = CWeight(l1_alpha(0x50), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x51] = CWeight(l1_alpha(0x51), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x52] = CWeight(l1_alpha(0x52), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x53] = CWeight(l1_alpha(0x53), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x54] = CWeight(l1_alpha(0x54), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x55] = CWeight(l1_alpha(0x55), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x56] = CWeight(l1_alpha(0x56), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x57] = CWeight(l1_alpha(0x57), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x58] = CWeight(l1_alpha(0x58), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x59] = CWeight(l1_alpha(0x59), L2_BLANK, L3_BLANK, L4_CAP);
    t[0x5a] = CWeight(l1_alpha(0x5a), L2_BLANK, L3_BLANK, L4_CAP);

    // 0x5b-0x60 punctuation
    t[0x5b] = CWeight(IGNORE, IGNORE, L3_L_BRACKET, IGNORE);
    t[0x5c] = CWeight(IGNORE, IGNORE, L3_BK_SOLIDUS, IGNORE);
    t[0x5d] = CWeight(IGNORE, IGNORE, L3_R_BRACKET, IGNORE);
    t[0x5e] = CWeight(IGNORE, IGNORE, L3_CIRCUMFLEX, IGNORE);
    t[0x5f] = CWeight(IGNORE, IGNORE, L3_LOW_LINE, IGNORE);
    t[0x60] = CWeight(IGNORE, IGNORE, L3_GRAVE, IGNORE);

    // 0x61-0x7a  a-z (lowercase)
    t[0x61] = CWeight(l1_alpha(0x61), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x62] = CWeight(l1_alpha(0x62), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x63] = CWeight(l1_alpha(0x63), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x64] = CWeight(l1_alpha(0x64), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x65] = CWeight(l1_alpha(0x65), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x66] = CWeight(l1_alpha(0x66), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x67] = CWeight(l1_alpha(0x67), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x68] = CWeight(l1_alpha(0x68), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x69] = CWeight(l1_alpha(0x69), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6a] = CWeight(l1_alpha(0x6a), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6b] = CWeight(l1_alpha(0x6b), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6c] = CWeight(l1_alpha(0x6c), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6d] = CWeight(l1_alpha(0x6d), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6e] = CWeight(l1_alpha(0x6e), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x6f] = CWeight(l1_alpha(0x6f), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x70] = CWeight(l1_alpha(0x70), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x71] = CWeight(l1_alpha(0x71), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x72] = CWeight(l1_alpha(0x72), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x73] = CWeight(l1_alpha(0x73), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x74] = CWeight(l1_alpha(0x74), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x75] = CWeight(l1_alpha(0x75), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x76] = CWeight(l1_alpha(0x76), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x77] = CWeight(l1_alpha(0x77), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x78] = CWeight(l1_alpha(0x78), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x79] = CWeight(l1_alpha(0x79), L2_BLANK, L3_BLANK, L4_MIN);
    t[0x7a] = CWeight(l1_alpha(0x7a), L2_BLANK, L3_BLANK, L4_MIN);

    // 0x7b-0x7e punctuation
    t[0x7b] = CWeight(IGNORE, IGNORE, L3_L_BRACE, IGNORE);
    t[0x7c] = CWeight(IGNORE, IGNORE, L3_V_LINE, IGNORE);
    t[0x7d] = CWeight(IGNORE, IGNORE, L3_R_BRACE, IGNORE);
    t[0x7e] = CWeight(IGNORE, IGNORE, L3_TILDE, IGNORE);

    // 0xa0 NBSP
    t[0xa0] = CWeight(IGNORE, IGNORE, L3_NB_SACE, IGNORE);

    // Thai consonants 0xa1-0xce
    t[0xa1] = CWeight(L1_KO_KAI, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa2] = CWeight(L1_KHO_KHAI, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa3] = CWeight(L1_KHO_KHUAT, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa4] = CWeight(L1_KHO_KHWAI, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa5] = CWeight(L1_KHO_KHON, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa6] = CWeight(L1_KHO_RAKHANG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa7] = CWeight(L1_NGO_NGU, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa8] = CWeight(L1_CHO_CHAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xa9] = CWeight(L1_CHO_CHING, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xaa] = CWeight(L1_CHO_CHANG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xab] = CWeight(L1_SO_SO, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xac] = CWeight(L1_CHO_CHOE, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xad] = CWeight(L1_YO_YING, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xae] = CWeight(L1_DO_CHADA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xaf] = CWeight(L1_TO_PATAK, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb0] = CWeight(L1_THO_THAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb1] = CWeight(L1_THO_NANGMONTHO, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb2] = CWeight(L1_THO_PHUTHAO, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb3] = CWeight(L1_NO_NEN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb4] = CWeight(L1_DO_DEK, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb5] = CWeight(L1_TO_TAO, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb6] = CWeight(L1_THO_THUNG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb7] = CWeight(L1_THO_THAHAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb8] = CWeight(L1_THO_THONG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xb9] = CWeight(L1_NO_NU, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xba] = CWeight(L1_BO_BAIMAI, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xbb] = CWeight(L1_PO_PLA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xbc] = CWeight(L1_PHO_PHUNG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xbd] = CWeight(L1_FO_FA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xbe] = CWeight(L1_PHO_PHAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xbf] = CWeight(L1_FO_FAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc0] = CWeight(L1_PHO_SAMPHAO, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc1] = CWeight(L1_MO_MA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc2] = CWeight(L1_YO_YAK, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc3] = CWeight(L1_RO_RUA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc4] = CWeight(L1_RU, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc5] = CWeight(L1_LO_LING, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc6] = CWeight(L1_LU, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc7] = CWeight(L1_WO_WAEN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc8] = CWeight(L1_SO_SALA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xc9] = CWeight(L1_SO_RUSI, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xca] = CWeight(L1_SO_SUA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xcb] = CWeight(L1_HO_HIP, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xcc] = CWeight(L1_LO_CHULA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xcd] = CWeight(L1_O_ANG, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xce] = CWeight(L1_HO_NOKHUK, L2_BLANK, L3_BLANK, L4_BLK);

    // 0xcf PAIYANNOI
    t[0xcf] = CWeight(IGNORE, IGNORE, L3_PAIYAN_NOI, IGNORE);

    // Thai vowels / diacritics
    t[0xd0] = CWeight(L1_SARA_A, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd1] = CWeight(L1_MAI_HAN_AKAT, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd2] = CWeight(L1_SARA_AA, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd3] = CWeight(L1_SARA_AM, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd4] = CWeight(L1_SARA_I, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd5] = CWeight(L1_SARA_II, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd6] = CWeight(L1_SARA_UE, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd7] = CWeight(L1_SARA_UEE, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd8] = CWeight(L1_SARA_U, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xd9] = CWeight(L1_SARA_UU, L2_BLANK, L3_BLANK, L4_BLK);

    // 0xda PHINTHU — no L0 weight, secondary L2_PINTU
    t[0xda] = CWeight(IGNORE, L2_PINTU, L3_BLANK, L4_BLK);

    // 0xdf SYMBOL_BAHT
    t[0xdf] = CWeight(IGNORE, IGNORE, L3_BAHT, IGNORE);

    // Leading vowels
    t[0xe0] = CWeight(L1_SARA_E, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xe1] = CWeight(L1_SARA_AE, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xe2] = CWeight(L1_SARA_O, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xe3] = CWeight(L1_SARA_AI_MAIMUAN, L2_BLANK, L3_BLANK, L4_BLK);
    t[0xe4] = CWeight(L1_SARA_AI_MAIMALAI, L2_BLANK, L3_BLANK, L4_BLK);

    // 0xe5 LAKKHANGYAO — same L0 as SARA_AA but L4_EXT
    t[0xe5] = CWeight(L1_SARA_AA, L2_BLANK, L3_BLANK, L4_EXT);

    // 0xe6 MAIYAMOK
    t[0xe6] = CWeight(IGNORE, IGNORE, L3_MAI_YAMOK, IGNORE);

    // 0xe7 MAITAIKHU
    t[0xe7] = CWeight(IGNORE, L2_TYKHU, L3_BLANK, L4_BLK);

    // Tone marks
    t[0xe8] = CWeight(IGNORE, L2_TONE1, L3_BLANK, L4_BLK);
    t[0xe9] = CWeight(IGNORE, L2_TONE2, L3_BLANK, L4_BLK);
    t[0xea] = CWeight(IGNORE, L2_TONE3, L3_BLANK, L4_BLK);
    t[0xeb] = CWeight(IGNORE, L2_TONE4, L3_BLANK, L4_BLK);

    // 0xec THANTHAKHAT
    t[0xec] = CWeight(IGNORE, L2_GARAN, L3_BLANK, L4_BLK);

    // 0xed NIKHAHIT — has L0 primary weight
    t[0xed] = CWeight(L1_NKHIT, L2_BLANK, L3_BLANK, L4_BLK);

    // 0xee YAMAKKAN
    t[0xee] = CWeight(IGNORE, L2_YAMAK, L3_BLANK, L4_BLK);

    // 0xef FONGMAN
    t[0xef] = CWeight(IGNORE, IGNORE, L3_FONGMAN, IGNORE);

    // Thai digits 0xf0-0xf9 → same L0 as ASCII digits but L2_THAII secondary
    t[0xf0] = CWeight(L1_08, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf1] = CWeight(L1_18, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf2] = CWeight(L1_28, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf3] = CWeight(L1_38, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf4] = CWeight(L1_48, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf5] = CWeight(L1_58, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf6] = CWeight(L1_68, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf7] = CWeight(L1_78, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf8] = CWeight(L1_88, L2_THAII, L3_BLANK, L4_BLK);
    t[0xf9] = CWeight(L1_98, L2_THAII, L3_BLANK, L4_BLK);

    // 0xfa ANGKHANKHU
    t[0xfa] = CWeight(IGNORE, IGNORE, L3_ANGKHANKHU, IGNORE);

    // 0xfb KHOMUT
    t[0xfb] = CWeight(IGNORE, IGNORE, L3_KHOMUT, IGNORE);

    t
};

// ---------------------------------------------------------------------------
// Collation helpers
// ---------------------------------------------------------------------------

/// Advance `pos` forward in `s` past any bytes whose weight at `level` is
/// IGNORE, returning the index of the next non-ignored byte (or s.len()).
#[inline]
fn next_non_ignore(s: &[u8], mut pos: usize, level: usize) -> usize {
    while pos < s.len() && weight(s[pos], level) == IGNORE {
        pos += 1;
    }
    pos
}

// ---------------------------------------------------------------------------
// th_strcoll
// ---------------------------------------------------------------------------

/// Compare two TIS-620 strings using Thai collation order.
pub fn th_strcoll(s1: &[u8], s2: &[u8]) -> Ordering {
    use Ordering::*;

    // --- Fast path: skip identical prefix -----------------------------------
    let common = s1.iter().zip(s2.iter()).take_while(|(a, b)| a == b).count();
    let (s1, s2) = (&s1[common..], &s2[common..]);

    if s1.is_empty() && s2.is_empty() {
        return Equal;
    }

    // --- Level 0: primary (with leading-vowel swap) -------------------------
    {
        let mut p1 = next_non_ignore(s1, 0, 0);
        let mut p2 = next_non_ignore(s2, 0, 0);

        while p1 < s1.len() && p2 < s2.len() {
            let c1 = s1[p1];
            let c2 = s2[p2];
            let w1 = weight(c1, 0);
            let w2 = weight(c2, 0);

            if th_isldvowel(c1) {
                // c1 is a leading vowel: swap with the next non-ignore char.
                let q1 = next_non_ignore(s1, p1 + 1, 0);
                let ww1 = if q1 < s1.len() { weight(s1[q1], 0) } else { IGNORE };

                if th_isldvowel(c2) {
                    // Both leading vowels.
                    let q2 = next_non_ignore(s2, p2 + 1, 0);
                    let ww2 = if q2 < s2.len() { weight(s2[q2], 0) } else { IGNORE };

                    if ww1 != ww2 {
                        return ww1.cmp(&ww2);
                    }
                    if w1 != w2 {
                        return w1.cmp(&w2);
                    }
                    p1 = next_non_ignore(s1, q1 + 1, 0);
                    p2 = next_non_ignore(s2, q2 + 1, 0);
                } else {
                    // c1 leading vowel, c2 not.
                    if ww1 != w2 {
                        return ww1.cmp(&w2);
                    }
                    // Equal primary: leading vowel sorts after.
                    return Greater;
                }
            } else if th_isldvowel(c2) {
                // c2 leading vowel, c1 not.
                let q2 = next_non_ignore(s2, p2 + 1, 0);
                let ww2 = if q2 < s2.len() { weight(s2[q2], 0) } else { IGNORE };

                if w1 != ww2 {
                    return w1.cmp(&ww2);
                }
                return Less;
            } else {
                if w1 != w2 {
                    return w1.cmp(&w2);
                }
                p1 = next_non_ignore(s1, p1 + 1, 0);
                p2 = next_non_ignore(s2, p2 + 1, 0);
            }
        }

        // Exhaust remaining non-ignore chars.
        p1 = next_non_ignore(s1, p1, 0);
        p2 = next_non_ignore(s2, p2, 0);
        if p1 < s1.len() {
            return Greater;
        }
        if p2 < s2.len() {
            return Less;
        }
    }

    // --- Levels 1-3: simple linear scan ------------------------------------
    for level in 1..=3usize {
        let mut p1 = next_non_ignore(s1, 0, level);
        let mut p2 = next_non_ignore(s2, 0, level);

        while p1 < s1.len() && p2 < s2.len() {
            let w1 = weight(s1[p1], level);
            let w2 = weight(s2[p2], level);
            if w1 != w2 {
                return w1.cmp(&w2);
            }
            p1 = next_non_ignore(s1, p1 + 1, level);
            p2 = next_non_ignore(s2, p2 + 1, level);
        }

        p1 = next_non_ignore(s1, p1, level);
        p2 = next_non_ignore(s2, p2, level);
        if p1 < s1.len() {
            return Greater;
        }
        if p2 < s2.len() {
            return Less;
        }
    }

    Equal
}

// ---------------------------------------------------------------------------
// th_strxfrm
// ---------------------------------------------------------------------------

/// Produce a sort key for `src` such that byte-wise comparison of keys gives
/// the same order as `th_strcoll`.
///
/// Encoding:
///   * Level-0 weights (with leading-vowel swap applied)
///   * 0x01 separator
///   * Level-1 weights (non-ignore only)
///   * 0x01 separator
///   * Level-2 weights (non-ignore only)
///   * 0x01 separator
///   * Level-3 weights (non-ignore only)
pub fn th_strxfrm(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len() * 2);

    // Level 0 — with leading-vowel swap.
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        let w = weight(c, 0);
        if w == IGNORE {
            i += 1;
            continue;
        }
        if th_isldvowel(c) {
            // Swap: emit next-consonant weight first, then vowel.
            let j = next_non_ignore(src, i + 1, 0);
            if j < src.len() {
                out.push(weight(src[j], 0));
                out.push(w);
                i = j + 1;
            } else {
                out.push(w);
                i += 1;
            }
        } else {
            out.push(w);
            i += 1;
        }
    }

    // Levels 1-3.
    for level in 1..=3usize {
        out.push(0x01); // level separator
        for &c in src.iter() {
            let w = weight(c, level);
            if w != IGNORE {
                out.push(w);
            }
        }
    }

    out
}

// ---------------------------------------------------------------------------
// ThaiStr wrapper
// ---------------------------------------------------------------------------

/// A byte string that compares using Thai collation order.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ThaiStr(pub Vec<u8>);

impl PartialOrd for ThaiStr {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ThaiStr {
    fn cmp(&self, other: &Self) -> Ordering {
        th_strcoll(&self.0, &other.0)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use Ordering::*;

    #[test]
    fn ko_kai_less_than_kho_khai() {
        // 0xa1 KO_KAI has L0 weight 40, 0xa2 KHO_KHAI has L0 weight 41.
        assert_eq!(th_strcoll(b"\xa1", b"\xa2"), Less);
    }

    #[test]
    fn equal_strings() {
        assert_eq!(th_strcoll(b"\xa1\xa2", b"\xa1\xa2"), Equal);
    }

    #[test]
    fn empty_strings() {
        assert_eq!(th_strcoll(b"", b""), Equal);
    }

    #[test]
    fn longer_string_greater() {
        assert_eq!(th_strcoll(b"\xa1\xa2", b"\xa1"), Greater);
        assert_eq!(th_strcoll(b"\xa1", b"\xa1\xa2"), Less);
    }

    #[test]
    fn ascii_case_ordering() {
        // L4_MIN=5 < L4_CAP=6, so lowercase sorts before uppercase.
        assert_eq!(th_strcoll(b"a", b"A"), Less);
        assert_eq!(th_strcoll(b"A", b"a"), Greater);
    }

    #[test]
    fn thai_digit_vs_ascii_digit() {
        // 0xf0 (Thai 0) and 0x30 (ASCII 0) both have L0=L1_08; Thai has
        // L2_THAII while ASCII has L2_BLANK.  THAII > BLANK so Thai digit
        // sorts after ASCII digit.
        assert_eq!(th_strcoll(b"\xf0", b"\x30"), Greater);
    }

    #[test]
    fn strxfrm_preserves_order() {
        let k1 = th_strxfrm(b"\xa1");
        let k2 = th_strxfrm(b"\xa2");
        assert!(k1 < k2, "strxfrm key for KO_KAI should sort before KHO_KHAI");
    }

    #[test]
    fn thai_str_ord() {
        let a = ThaiStr(b"\xa1".to_vec());
        let b = ThaiStr(b"\xa2".to_vec());
        assert!(a < b);
        let mut v = vec![b.clone(), a.clone()];
        v.sort();
        assert_eq!(v[0], a);
    }
}
