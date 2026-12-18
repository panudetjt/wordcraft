//! WTT character class table and 17×17 composability-operation matrix.
#![allow(dead_code)]

/// WTT 2.0 character classes for Thai / TIS-620 characters.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WttClass {
    Ctrl = 0,
    Non = 1,
    Cons = 2,
    Lv = 3,
    Fv1 = 4,
    Fv2 = 5,
    Fv3 = 6,
    Bv1 = 7,
    Bv2 = 8,
    Bd = 9,
    Tone = 10,
    Ad1 = 11,
    Ad2 = 12,
    Ad3 = 13,
    Av1 = 14,
    Av2 = 15,
    Av3 = 16,
}

/// WTT input/output composability operations.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WttOp {
    /// Accept — the two characters compose into the same cluster.
    Cp = 1,
    /// Reject — start new cluster, do NOT output the pending character.
    Xc = 2,
    /// Accept — accept into cluster (alias used in original C: AC).
    Ac = 3,
    /// Reject — start new cluster, output the pending character first.
    Rj = 4,
    /// Start a new cluster, outputting the pending character first.
    Sr = 5,
}

use WttClass::*;
use WttOp::*;

/// Full 256-entry WTT character-class table (TACchtype_[256] from wtt.c).
pub const CHTYPE: [WttClass; 256] = [
    // 0x00-0x07
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x08-0x0f
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x10-0x17
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x18-0x1f
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x20-0x27
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x28-0x2f
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x30-0x37
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x38-0x3f
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x40-0x47
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x48-0x4f
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x50-0x57
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x58-0x5f
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x60-0x67
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x68-0x6f
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x70-0x77
    Non, Non, Non, Non, Non, Non, Non, Non, // 0x78-0x7f  (0x7f = DEL = CTRL)
    Non, Non, Non, Non, Non, Non, Non, Ctrl, // 0x80-0x87
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x88-0x8f
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x90-0x97
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0x98-0x9f
    Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, Ctrl, // 0xa0 = NBSP = NON
    Non,  // 0xa1-0xa7: consonants KO_KAI..NGO_NGU
    Cons, Cons, Cons, Cons, Cons, Cons, Cons, // 0xa8-0xaf: CHO_CHAN..TO_PATAK
    Cons, Cons, Cons, Cons, Cons, Cons, Cons, Cons, // 0xb0-0xb7: THO_THAN..THO_THAHAN
    Cons, Cons, Cons, Cons, Cons, Cons, Cons, Cons, // 0xb8-0xbf: THO_THONG..FO_FAN
    Cons, Cons, Cons, Cons, Cons, Cons, Cons, Cons, // 0xc0-0xc3: PHO_SAMPHAO, MO_MA, YO_YAK, RO_RUA
    Cons, Cons, Cons, Cons, // 0xc4 RU = FV3
    Fv3,  // 0xc5 LO_LING = CONS
    Cons, // 0xc6 LU = FV3
    Fv3,  // 0xc7 WO_WAEN = CONS
    Cons, // 0xc8-0xcf: SO_SALA..PAIYANNOI (last is NON)
    Cons, Cons, Cons, Cons, Cons, Cons, Cons, Non,
    // 0xd0-0xd7: SARA_A(FV1), MAI_HAN_AKAT(AV2), SARA_AA(FV1), SARA_AM(FV1),
    //            SARA_I(AV1), SARA_II(AV3), SARA_UE(AV2), SARA_UEE(AV3)
    Fv1, Av2, Fv1, Fv1, Av1, Av3, Av2, Av3, // 0xd8-0xdf: SARA_U(BV1), SARA_UU(BV2), PHINTHU(BD), 0xdb-0xde(NON), SYMBOL_BAHT(NON)
    Bv1, Bv2, Bd, Non, Non, Non, Non, Non,
    // 0xe0-0xe7: SARA_E(LV), SARA_AE(LV), SARA_O(LV), SARA_AI_MAIMUAN(LV),
    //            SARA_AI_MAIMALAI(LV), LAKKHANGYAO(FV2), MAIYAMOK(NON), MAITAIKHU(AD2)
    Lv, Lv, Lv, Lv, Lv, Fv2, Non, Ad2,
    // 0xe8-0xef: MAI_EK(TONE), MAI_THO(TONE), MAI_TRI(TONE), MAI_CHATTAWA(TONE),
    //            THANTHAKHAT(AD1), NIKHAHIT(AD1), YAMAKKAN(AD3), FONGMAN(NON)
    Tone, Tone, Tone, Tone, Ad1, Ad1, Ad3, Non, // 0xf0-0xf7: Thai digits 0-7 = NON
    Non, Non, Non, Non, Non, Non, Non, Non, // 0xf8-0xff: Thai digits 8-9 = NON, ANGKHANKHU=NON, KHOMUT=NON, 0xfc-0xfe=NON, 0xff=CTRL
    Non, Non, Non, Non, Non, Non, Non, Ctrl,
];

/// 17×17 input/output operation matrix (TACio_op_[17][17] from wtt.c).
/// Row = leading character class, column = following character class.
/// Order: Ctrl Non Cons Lv Fv1 Fv2 Fv3 Bv1 Bv2 Bd Tone Ad1 Ad2 Ad3 Av1 Av2 Av3
pub const IO_OP: [[WttOp; 17]; 17] = [
    // CTRL
    [Xc, Ac, Ac, Ac, Ac, Ac, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // NON
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // CONS
    [Xc, Ac, Ac, Ac, Ac, Sr, Ac, Cp, Cp, Cp, Cp, Cp, Cp, Cp, Cp, Cp, Cp],
    // LV
    [Xc, Sr, Ac, Sr, Sr, Sr, Sr, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // FV1
    [Xc, Ac, Ac, Ac, Ac, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // FV2
    [Xc, Ac, Ac, Ac, Ac, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // FV3
    [Xc, Ac, Ac, Ac, Sr, Ac, Sr, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // BV1
    [Xc, Ac, Ac, Ac, Ac, Sr, Ac, Rj, Rj, Rj, Cp, Cp, Rj, Rj, Rj, Rj, Rj],
    // BV2
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Cp, Rj, Rj, Rj, Rj, Rj, Rj],
    // BD
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // TONE
    [Xc, Ac, Ac, Ac, Ac, Ac, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // AD1
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // AD2
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // AD3
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj, Rj],
    // AV1
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Cp, Cp, Rj, Rj, Rj, Rj, Rj],
    // AV2
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Cp, Rj, Rj, Rj, Rj, Rj, Rj],
    // AV3
    [Xc, Ac, Ac, Ac, Sr, Sr, Ac, Rj, Rj, Rj, Cp, Rj, Cp, Rj, Rj, Rj, Rj],
];

/// Return the WTT character class for a byte value.
#[inline]
pub fn wtt_class(c: u8) -> WttClass {
    CHTYPE[c as usize]
}

/// Return the WTT I/O composability operation for two consecutive bytes.
#[inline]
pub fn wtt_io_op(c1: u8, c2: u8) -> WttOp {
    IO_OP[wtt_class(c1) as usize][wtt_class(c2) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ko_kai_is_cons() {
        // 0xa1 = TIS_KO_KAI should be Cons
        assert_eq!(wtt_class(0xa1), WttClass::Cons);
    }

    #[test]
    fn cons_cons_is_ac() {
        assert_eq!(IO_OP[WttClass::Cons as usize][WttClass::Cons as usize], WttOp::Ac);
    }

    #[test]
    fn ctrl_entries() {
        assert_eq!(wtt_class(0x00), WttClass::Ctrl);
        assert_eq!(wtt_class(0x7f), WttClass::Ctrl);
        assert_eq!(wtt_class(0x80), WttClass::Ctrl);
        assert_eq!(wtt_class(0xff), WttClass::Ctrl);
    }

    #[test]
    fn vowel_classes() {
        assert_eq!(wtt_class(0xe0), WttClass::Lv); // SARA_E
        assert_eq!(wtt_class(0xd4), WttClass::Av1); // SARA_I
        assert_eq!(wtt_class(0xd1), WttClass::Av2); // MAI_HAN_AKAT
        assert_eq!(wtt_class(0xd5), WttClass::Av3); // SARA_II
        assert_eq!(wtt_class(0xd8), WttClass::Bv1); // SARA_U
        assert_eq!(wtt_class(0xd9), WttClass::Bv2); // SARA_UU
    }

    #[test]
    fn paiyannoi_is_non() {
        assert_eq!(wtt_class(0xcf), WttClass::Non);
    }

    #[test]
    fn ru_lu_are_fv3() {
        assert_eq!(wtt_class(0xc4), WttClass::Fv3); // RU
        assert_eq!(wtt_class(0xc6), WttClass::Fv3); // LU
    }

    #[test]
    fn cons_to_bv1_is_cp() {
        assert_eq!(wtt_io_op(0xa1, 0xd8), WttOp::Cp); // CONS -> BV1
    }

    #[test]
    fn non_to_fv1_is_sr() {
        assert_eq!(wtt_io_op(0x20, 0xd0), WttOp::Sr); // NON -> FV1
    }
}
