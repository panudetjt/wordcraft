// src/brk/brk_ctype.rs — Break class table and break operation table.
//

#![cfg(feature = "word-break")]

// ---------------------------------------------------------------------------
// Break class
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BrkClass {
    Thai = 0,
    Alpha = 1,
    Num = 2,
    Nbb = 3,
    Nba = 4,
    Nb = 5,
    Mb = 6,
    Space = 7,
    Quote = 8,
    Hyphen = 9,
    Close = 10,
    NumNbb = 11,
    NumCur = 12,
    NumNb = 13,
    Term = 14,
}

pub const BRK_CLASS_COUNT: usize = 15;

// ---------------------------------------------------------------------------
// Break operation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BrkOp {
    Prohibited = 0,
    Allowed = 1,
    Indirect = 2,
}

// ---------------------------------------------------------------------------
// 256-entry character-class table (from brk-ctype.c _char_class[])
// ---------------------------------------------------------------------------

use BrkClass::*;

pub static CHAR_CLASS: [BrkClass; 256] = [
    // 0x00-0x08: control characters -> Nbb
    Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb,   // 0x09: HT -> Space
    Space, // 0x0a-0x0d: LF VT FF CR -> Mb
    Mb, Mb, Mb, Mb, // 0x0e-0x1f: control -> Nbb
    Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb,    // 0x20: SPACE -> Space
    Space,  // 0x21: !  -> Nbb
    Nbb,    // 0x22: "  -> Quote
    Quote,  // 0x23: #  -> Quote
    Quote,  // 0x24: $  -> NumCur
    NumCur, // 0x25: %  -> NumNbb
    NumNbb, // 0x26: &  -> Alpha
    Alpha,  // 0x27: '  -> Quote
    Quote,  // 0x28: (  -> Nba
    Nba,    // 0x29: )  -> Close
    Close,  // 0x2a: *  -> Alpha
    Alpha,  // 0x2b: +  -> NumCur
    NumCur, // 0x2c: ,  -> NumNb
    NumNb,  // 0x2d: -  -> Hyphen
    Hyphen, // 0x2e: .  -> NumNb
    NumNb,  // 0x2f: /  -> Nbb
    Nbb,    // 0x30-0x39: digits 0-9 -> Num
    Num, Num, Num, Num, Num, Num, Num, Num, Num, Num,   // 0x3a: :  -> NumNb
    NumNb, // 0x3b: ;  -> NumNb
    NumNb, // 0x3c: <  -> Alpha
    Alpha, // 0x3d: =  -> Alpha
    Alpha, // 0x3e: >  -> Alpha
    Alpha, // 0x3f: ?  -> Nbb
    Nbb,   // 0x40: @  -> Alpha
    Alpha, // 0x41-0x5a: A-Z -> Alpha
    Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha,
    Alpha, Alpha, Alpha, Alpha, Alpha, Alpha,  // 0x5b: [  -> Nba
    Nba,    // 0x5c: \  -> NumCur
    NumCur, // 0x5d: ]  -> Close
    Close,  // 0x5e: ^  -> Alpha
    Alpha,  // 0x5f: _  -> Alpha
    Alpha,  // 0x60: `  -> Alpha
    Alpha,  // 0x61-0x7a: a-z -> Alpha
    Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, Alpha,
    Alpha, Alpha, Alpha, Alpha, Alpha, Alpha, // 0x7b: {  -> Nba
    Nba,   // 0x7c: |  -> Space
    Space, // 0x7d: }  -> Close
    Close, // 0x7e: ~  -> Alpha
    Alpha, // 0x7f: DEL -> Nbb
    Nbb,   // 0x80-0x9f: C1 controls / undefined -> Nbb
    Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb, Nbb,
    Nbb, Nbb, Nbb, // 0xa0: NO-BREAK SPACE -> Nb
    Nb,  // 0xa1-0xce: Thai consonants and characters (46 entries: 0xa1..=0xce)
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xa1-0xa8
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xa9-0xb0
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xb1-0xb8
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xb9-0xc0
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xc1-0xc8
    Thai, Thai, Thai, Thai, Thai, Thai, // 0xc9-0xce
    // 0xcf: PAIYANNOI -> Nbb
    Nbb, // 0xd0-0xda: Thai vowels / tone marks -> Thai (11 entries)
    Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, Thai, // 0xdb-0xde: undefined -> Nbb
    Nbb, Nbb, Nbb, Nbb,    // 0xdf: BAHT SYMBOL -> NumCur
    NumCur, // 0xe0-0xe5: Thai vowels -> Thai
    Thai, Thai, Thai, Thai, Thai, Thai, // 0xe6: MAIYAMOK -> Nbb
    Nbb,  // 0xe7-0xed: Thai diacritics/tones -> Thai
    Thai, Thai, Thai, Thai, Thai, Thai, Thai,  // 0xee: YAMAKKAN -> Thai
    Thai,  // 0xef: FONGMAN -> Alpha
    Alpha, // 0xf0-0xf9: Thai digits -> Num
    Num, Num, Num, Num, Num, Num, Num, Num, Num, Num, // 0xfa-0xfb: ANGKHANKHU, KHOMUT -> Term
    Term, Term, // 0xfc-0xff: undefined -> Nbb
    Nbb, Nbb, Nbb, Nbb,
];

// ---------------------------------------------------------------------------
// 15×15 break operation table (from brk-ctype.c _break_table[][])
// Row index = previous class, column index = new class.
// ---------------------------------------------------------------------------

use BrkOp::*;

#[rustfmt::skip]
pub static BREAK_TABLE: [[BrkOp; BRK_CLASS_COUNT]; BRK_CLASS_COUNT] = [
    //             THA        ALP        NUM        NBB        NBA        NB         MB         SPA        QUO        HYP        CLO        NumNbb     NumCur     NumNb      TERM
    /* THAI   */ [ Indirect,  Allowed,   Indirect,  Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Indirect,  Allowed,   Prohibited,Indirect  ],
    /* ALPHA  */ [ Allowed,   Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Indirect  ],
    /* NUM    */ [ Allowed,   Indirect,  Indirect,  Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Prohibited,Prohibited,Indirect  ],
    /* NBB    */ [ Allowed,   Allowed,   Allowed,   Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Allowed,   Prohibited,Indirect  ],
    /* NBA    */ [ Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited,Prohibited],
    /* NB     */ [ Indirect,  Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Indirect  ],
    /* MB     */ [ Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed,   Allowed   ],
    /* SPACE  */ [ Allowed,   Allowed,   Allowed,   Prohibited,Allowed,   Allowed,   Prohibited,Prohibited,Allowed,   Allowed,   Prohibited,Allowed,   Allowed,   Prohibited,Allowed   ],
    /* QUOTE  */ [ Indirect,  Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Indirect,  Indirect,  Prohibited,Indirect  ],
    /* HYPHEN */ [ Allowed,   Allowed,   Indirect,  Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Allowed,   Allowed,   Prohibited,Indirect  ],
    /* CLOSE  */ [ Allowed,   Indirect,  Allowed,   Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Prohibited,Prohibited,Prohibited,Indirect  ],
    /* NumNBB */ [ Allowed,   Allowed,   Allowed,   Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Allowed,   Prohibited,Allowed,   Allowed,   Prohibited,Indirect  ],
    /* NumCUR */ [ Allowed,   Indirect,  Prohibited,Prohibited,Prohibited,Indirect,  Prohibited,Prohibited,Indirect,  Prohibited,Prohibited,Allowed,   Indirect,  Prohibited,Indirect  ],
    /* NumNB  */ [ Allowed,   Allowed,   Indirect,  Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Allowed,   Allowed,   Prohibited,Indirect  ],
    /* TERM   */ [ Allowed,   Allowed,   Allowed,   Prohibited,Allowed,   Indirect,  Prohibited,Prohibited,Indirect,  Indirect,  Prohibited,Allowed,   Allowed,   Prohibited,Indirect  ],
];

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Return the break class for a TIS-620 byte.
#[inline]
pub fn brk_class(c: u8) -> BrkClass {
    CHAR_CLASS[c as usize]
}

/// Return the break operation between two adjacent break classes.
#[inline]
pub fn brk_op(prev: BrkClass, next: BrkClass) -> BrkOp {
    BREAK_TABLE[prev as usize][next as usize]
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_range() {
        // 0xa1 KO KAI -> Thai
        assert_eq!(brk_class(0xa1), BrkClass::Thai);
        // 0xce HO NOKHUK -> Thai
        assert_eq!(brk_class(0xce), BrkClass::Thai);
    }

    #[test]
    fn special_bytes() {
        assert_eq!(brk_class(0xcf), BrkClass::Nbb); // PAIYANNOI
        assert_eq!(brk_class(0xe6), BrkClass::Nbb); // MAIYAMOK
        assert_eq!(brk_class(0xef), BrkClass::Alpha); // FONGMAN
        assert_eq!(brk_class(0xdf), BrkClass::NumCur); // BAHT
        assert_eq!(brk_class(0xfa), BrkClass::Term); // ANGKHANKHU
        assert_eq!(brk_class(0xfb), BrkClass::Term); // KHOMUT
        assert_eq!(brk_class(0xa0), BrkClass::Nb); // NBSP
    }

    #[test]
    fn break_table_spot() {
        // Thai -> Alpha: Allowed
        assert_eq!(brk_op(BrkClass::Thai, BrkClass::Alpha), BrkOp::Allowed);
        // NBA -> anything: Prohibited
        assert_eq!(brk_op(BrkClass::Nba, BrkClass::Thai), BrkOp::Prohibited);
        // Space -> Alpha: Allowed
        assert_eq!(brk_op(BrkClass::Space, BrkClass::Alpha), BrkOp::Allowed);
    }
}
