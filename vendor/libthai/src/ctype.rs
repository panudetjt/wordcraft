//! Thai character classification tables and predicates.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Bit-flag constants (from thctype.h)
// ---------------------------------------------------------------------------
//
// _th_IStis          = 1<<0  = 0x001  (is a valid TIS-620 / ISO 8859-11 byte)
// _th_IScons         = 1<<1  = 0x002
// _th_CClassMsk      = 0x00e  (bits 1-3)
//   _th_CCtailless   = (0<<2)|_th_IScons = 0x002
//   _th_CCovershoot  = (1<<2)|_th_IScons = 0x006
//   _th_CCundershoot = (2<<2)|_th_IScons = 0x00a
//   _th_CCundersplit = (3<<2)|_th_IScons = 0x00e
// _th_ISvowel        = 1<<4  = 0x010
// _th_VClassMsk      = 0x070  (bits 4-6)
//   _th_VCflvowel    = (0<<5)|_th_ISvowel = 0x010
//   _th_VCldvowel    = (1<<5)|_th_ISvowel = 0x030
//   _th_VCupvowel    = (2<<5)|_th_ISvowel = 0x050
//   _th_VCblvowel    = (3<<5)|_th_ISvowel = 0x070
// _th_IStone         = 1<<7  = 0x080
// _th_ISdiac         = 1<<8  = 0x100
// _th_ISdigit        = 1<<9  = 0x200
// _th_ISpunct        = 1<<10 = 0x400

// Shorthand values used to build CTYPE_TBL:
const NONE: u16 = 0x000; // not in TIS-620 (0x80-0xa0, gaps)
const CNTRL: u16 = 0x001; // control / TIS-valid byte
const SPACE: u16 = 0x001; // space (also IStis)
const EDIGIT: u16 = 0x201; // ASCII digit
const ELOWER: u16 = 0x001; // ASCII lower (IStis only)
const EUPPER: u16 = 0x001; // ASCII upper (IStis only)
const EPUNCT: u16 = 0x401; // ASCII punctuation
const TCONS: u16 = 0x003; // Thai consonant, tailless
const TCONS_OS: u16 = 0x007; // Thai consonant, overshoot
const TCONS_US: u16 = 0x00b; // Thai consonant, undershoot
const TCONS_SP: u16 = 0x00f; // Thai consonant, undersplit
const TFLVOWEL: u16 = 0x011; // Thai following / floor vowel
const TLDVOWEL: u16 = 0x031; // Thai leading vowel
const TUPVOWEL: u16 = 0x051; // Thai upper vowel
const TBLVOWEL: u16 = 0x071; // Thai below vowel
const TTONE: u16 = 0x081; // Thai tone mark
const TDIAC: u16 = 0x101; // Thai diacritic
const TDIGIT: u16 = 0x201; // Thai digit
const TPUNCT: u16 = 0x401; // Thai punctuation

/// 256-entry character-classification table (_th_ctype_tbl[] from thctype.c).
pub const CTYPE_TBL: [u16; 256] = [
    // 0x00-0x08: control characters
    CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, // 0x09 HT, 0x0a LF: space-class in TIS context
    SPACE, SPACE, // 0x0b VT: control
    CNTRL, // 0x0c FF, 0x0d CR: space
    SPACE, SPACE, // 0x0e-0x1f: control
    CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL, CNTRL,
    // 0x20: space
    SPACE, // 0x21-0x2f: ASCII punctuation (!, ", #, $, %, &, ', (, ), *, +, comma, -, ., /)
    EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT,
    // 0x30-0x39: ASCII digits
    EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, EDIGIT, // 0x3a-0x40: ASCII punctuation (:, ;, <, =, >, ?, @)
    EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, // 0x41-0x5a: ASCII uppercase A-Z
    EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER,
    EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, EUPPER, // 0x5b-0x60: ASCII punctuation ([, \, ], ^, _, `)
    EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, EPUNCT, // 0x61-0x7a: ASCII lowercase a-z
    ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER,
    ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, ELOWER, // 0x7b-0x7e: ASCII punctuation ({, |, }, ~)
    EPUNCT, EPUNCT, EPUNCT, EPUNCT, // 0x7f: DEL
    CNTRL,  // 0x80-0xa0: not valid TIS-620 (C1 controls / undefined / NBSP handled below)
    NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, // 0x80-0x87
    NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, // 0x88-0x8f
    NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, // 0x90-0x97
    NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, // 0x98-0x9f
    NONE, // 0xa0 (NBSP — not Thai)
    // ---- Thai consonants 0xa1-0xce ----
    // 0xa1-0xac: KO_KAI .. CHO_CHOE  — all tailless
    TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, // 0xa1-0xa8
    TCONS, TCONS, TCONS, TCONS, // 0xa9-0xac
    // 0xad YO_YING: undersplit
    TCONS_SP, // 0xae DO_CHADA: undershoot
    TCONS_US, // 0xaf TO_PATAK: undershoot
    TCONS_US, // 0xb0 THO_THAN: undersplit
    TCONS_SP, // 0xb1-0xba: THO_NANGMONTHO .. BO_BAIMAI — tailless
    TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, TCONS, // 0xb1-0xb8
    TCONS, TCONS, // 0xb9-0xba
    // 0xbb PO_PLA: overshoot
    TCONS_OS, // 0xbc PHO_PHUNG: tailless
    TCONS,    // 0xbd FO_FA: overshoot
    TCONS_OS, // 0xbe PHO_PHAN: tailless
    TCONS,    // 0xbf FO_FAN: overshoot
    TCONS_OS, // 0xc0-0xc3: PHO_SAMPHAO, MO_MA, YO_YAK, RO_RUA — tailless
    TCONS, TCONS, TCONS, TCONS,
    // 0xc4 RU: following vowel (FV3 in WTT; in ctype it is a following vowel like FV)
    // The C thctype.c treats RU as TFLVOWEL (following / floor vowel).
    TFLVOWEL, // 0xc5 LO_LING: tailless consonant
    TCONS,    // 0xc6 LU: following vowel (same as RU)
    TFLVOWEL, // 0xc7-0xce: WO_WAEN .. HO_NOKHUK
    TCONS,    // 0xc7 WO_WAEN      — tailless
    TCONS,    // 0xc8 SO_SALA      — tailless
    TCONS,    // 0xc9 SO_RUSI      — tailless
    TCONS,    // 0xca SO_SUA       — tailless
    TCONS,    // 0xcb HO_HIP       — tailless
    TCONS_OS, // 0xcc LO_CHULA     — overshoot
    TCONS,    // 0xcd O_ANG        — tailless
    TCONS,    // 0xce HO_NOKHUK    — tailless
    // 0xcf PAIYANNOI: punctuation
    TPUNCT, // ---- Thai vowels, tone marks, diacritics ----
    // 0xd0 SARA_A: following vowel
    TFLVOWEL, // 0xd1 MAI_HAN_AKAT: upper vowel
    TUPVOWEL, // 0xd2 SARA_AA: following vowel
    TFLVOWEL, // 0xd3 SARA_AM: following vowel
    TFLVOWEL, // 0xd4 SARA_I: upper vowel
    TUPVOWEL, // 0xd5 SARA_II: upper vowel
    TUPVOWEL, // 0xd6 SARA_UE: upper vowel
    TUPVOWEL, // 0xd7 SARA_UEE: upper vowel
    TUPVOWEL, // 0xd8 SARA_U: below vowel
    TBLVOWEL, // 0xd9 SARA_UU: below vowel
    TBLVOWEL, // 0xda PHINTHU: below vowel
    TBLVOWEL, // 0xdb-0xde: undefined / reserved
    NONE, NONE, NONE, NONE,     // 0xdf SYMBOL_BAHT: punctuation
    TPUNCT,   // 0xe0 SARA_E: leading vowel
    TLDVOWEL, // 0xe1 SARA_AE: leading vowel
    TLDVOWEL, // 0xe2 SARA_O: leading vowel
    TLDVOWEL, // 0xe3 SARA_AI_MAIMUAN: leading vowel
    TLDVOWEL, // 0xe4 SARA_AI_MAIMALAI: leading vowel
    TLDVOWEL, // 0xe5 LAKKHANGYAO: following vowel
    TFLVOWEL, // 0xe6 MAIYAMOK: punctuation
    TPUNCT,   // 0xe7 MAITAIKHU: upper diacritic (AD2 in WTT, diac in ctype)
    TDIAC,    // 0xe8-0xeb: MAI_EK, MAI_THO, MAI_TRI, MAI_CHATTAWA — tone marks
    TTONE, TTONE, TTONE, TTONE,  // 0xec THANTHAKHAT: upper diacritic
    TDIAC,  // 0xed NIKHAHIT: upper diacritic
    TDIAC,  // 0xee YAMAKKAN: upper diacritic
    TDIAC,  // 0xef FONGMAN: punctuation
    TPUNCT, // 0xf0-0xf9: Thai digits 0-9
    TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, TDIGIT, // 0xfa ANGKHANKHU: punctuation
    TPUNCT, // 0xfb KHOMUT: punctuation
    TPUNCT, // 0xfc-0xff: undefined
    NONE, NONE, NONE, NONE,
];

/// 256-entry vertical-level table (_th_chlevel_tbl[] from thctype.c).
/// Positive = above base line, negative = below, 0 = at base.
///
/// Non-zero entries:
///   0xd1 MAI_HAN_AKAT =  1    0xd4 SARA_I      =  1    0xd5 SARA_II  =  1
///   0xd6 SARA_UE      =  1    0xd7 SARA_UEE    =  1    0xd8 SARA_U   = -1
///   0xd9 SARA_UU      = -1    0xda PHINTHU     = -1    0xe7 MAITAIKHU=  3
///   0xe8 MAI_EK       =  2    0xe9 MAI_THO     =  2    0xea MAI_TRI  =  2
///   0xeb MAI_CHATTAWA =  2    0xec THANTHAKHAT =  2    0xed NIKHAHIT =  3
///   0xee YAMAKKAN     =  1
#[rustfmt::skip]
pub const CHLEVEL_TBL: [i8; 256] = [
//  x0  x1  x2  x3  x4  x5  x6  x7  x8  x9  xa  xb  xc  xd  xe  xf
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x00
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x10
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x20
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x30
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x40
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x50
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x60
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x70
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x80
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0x90
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0xa0
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0xb0
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0xc0
    0,  1,  0,  0,  1,  1,  1,  1, -1, -1, -1,  0,  0,  0,  0,  0,  // 0xd0
    0,  0,  0,  0,  0,  0,  0,  3,  2,  2,  2,  2,  2,  3,  1,  0,  // 0xe0
    0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  // 0xf0
];

// ---------------------------------------------------------------------------
// Classification predicates
// ---------------------------------------------------------------------------

/// Returns `true` if `c` is a valid TIS-620 / ISO 8859-11 byte.
#[inline]
pub fn th_istis(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x001 != 0
}

/// Returns `true` if `c` is a Thai character (TIS-620 byte in the Thai range).
#[inline]
pub fn th_isthai(c: u8) -> bool {
    th_istis(c) && (c & 0x80 != 0)
}

/// Returns `true` if `c` is a 7-bit ASCII character.
#[inline]
pub fn th_iseng(c: u8) -> bool {
    c & 0x80 == 0
}

/// Returns `true` if `c` is a Thai consonant.
#[inline]
pub fn th_isthcons(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x002 != 0
}

/// Returns `true` if `c` is a Thai vowel (any class).
#[inline]
pub fn th_isthvowel(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x010 != 0
}

/// Returns `true` if `c` is a Thai tone mark.
#[inline]
pub fn th_isthtone(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x080 != 0
}

/// Returns `true` if `c` is a Thai diacritic.
#[inline]
pub fn th_isthdiac(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x100 != 0
}

/// Returns `true` if `c` is a Thai digit.
#[inline]
pub fn th_isthdigit(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x200 != 0
}

/// Returns `true` if `c` is a Thai punctuation mark.
#[inline]
pub fn th_isthpunct(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x400 != 0
}

/// Returns `true` if `c` is a tailless consonant.
#[inline]
pub fn th_istaillesscons(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x00e == 0x002
}

/// Returns `true` if `c` is an overshoot consonant (ascender).
#[inline]
pub fn th_isovershootcons(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x00e == 0x006
}

/// Returns `true` if `c` is an undershoot consonant (descender).
#[inline]
pub fn th_isundershootcons(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x00e == 0x00a
}

/// Returns `true` if `c` is an undersplit consonant.
#[inline]
pub fn th_isundersplitcons(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x00e == 0x00e
}

/// Returns `true` if `c` is a leading vowel.
#[inline]
pub fn th_isldvowel(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x070 == 0x030
}

/// Returns `true` if `c` is a following/floor vowel.
#[inline]
pub fn th_isflvowel(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x070 == 0x010
}

/// Returns `true` if `c` is an upper vowel.
#[inline]
pub fn th_isupvowel(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x070 == 0x050
}

/// Returns `true` if `c` is a below-line vowel.
#[inline]
pub fn th_isblvowel(c: u8) -> bool {
    CTYPE_TBL[c as usize] & 0x070 == 0x070
}

/// Returns the vertical level of a combining character.
#[inline]
pub fn th_chlevel(c: u8) -> i8 {
    CHLEVEL_TBL[c as usize]
}

/// Returns `true` if `c` is a combining character (non-zero vertical level).
#[inline]
pub fn th_iscombchar(c: u8) -> bool {
    CHLEVEL_TBL[c as usize] != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ko_kai_is_cons() {
        assert!(th_isthcons(0xa1), "KO KAI should be a Thai consonant");
    }

    #[test]
    fn chlevel_mai_han_akat() {
        assert_eq!(th_chlevel(0xd1), 1, "MAI_HAN_AKAT should be level 1");
    }

    #[test]
    fn chlevel_sara_u() {
        assert_eq!(th_chlevel(0xd8), -1, "SARA_U should be level -1");
    }

    #[test]
    fn chlevel_mai_ek() {
        assert_eq!(th_chlevel(0xe8), 2, "MAI_EK should be level 2");
    }

    #[test]
    fn chlevel_maitaikhu() {
        assert_eq!(th_chlevel(0xe7), 3, "MAITAIKHU should be level 3");
    }

    #[test]
    fn chlevel_nikhahit() {
        assert_eq!(th_chlevel(0xed), 3, "NIKHAHIT should be level 3");
    }

    #[test]
    fn chlevel_base_chars_zero() {
        assert_eq!(th_chlevel(0xa1), 0);
        assert_eq!(th_chlevel(0x41), 0);
        assert_eq!(th_chlevel(0x00), 0);
    }

    #[test]
    fn consonant_shapes() {
        assert!(th_istaillesscons(0xa1)); // KO_KAI
        assert!(th_isundersplitcons(0xad)); // YO_YING
        assert!(th_isundershootcons(0xae)); // DO_CHADA
        assert!(th_isundershootcons(0xaf)); // TO_PATAK
        assert!(th_isundersplitcons(0xb0)); // THO_THAN
        assert!(th_isovershootcons(0xbb)); // PO_PLA
        assert!(th_isovershootcons(0xbd)); // FO_FA
        assert!(th_isovershootcons(0xbf)); // FO_FAN
    }

    #[test]
    fn vowel_classes() {
        assert!(th_isldvowel(0xe0)); // SARA_E
        assert!(th_isldvowel(0xe1)); // SARA_AE
        assert!(th_isflvowel(0xd0)); // SARA_A
        assert!(th_isupvowel(0xd4)); // SARA_I
        assert!(th_isblvowel(0xd8)); // SARA_U
    }

    #[test]
    fn thai_digits() {
        for d in 0xf0u8..=0xf9 {
            assert!(th_isthdigit(d), "0x{:02x} should be a Thai digit", d);
        }
    }

    #[test]
    fn tone_marks() {
        for t in [0xe8u8, 0xe9, 0xea, 0xeb] {
            assert!(th_isthtone(t), "0x{:02x} should be a tone mark", t);
        }
    }

    #[test]
    fn diacritics() {
        for d in [0xe7u8, 0xec, 0xed, 0xee] {
            assert!(th_isthdiac(d), "0x{:02x} should be a diacritic", d);
        }
    }

    #[test]
    fn non_tis_bytes_are_zero() {
        for b in 0x80u8..=0xa0 {
            assert_eq!(CTYPE_TBL[b as usize], 0, "0x{:02x} should be NONE", b);
        }
    }
}
