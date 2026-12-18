//! TIS-620 ↔ Unicode character conversion tables and functions.
#![allow(dead_code)]

// None represents WC_ERR / TH_ERR (no valid mapping).

// ---------------------------------------------------------------------------
// TIS-620 → Unicode (standard encoding)
// ---------------------------------------------------------------------------
// tis620_0_uni_map_[128]: maps byte (i + 0x80) → Unicode code point.

static TIS620_0_UNI: [Option<char>; 128] = [
    // 0x80-0x87
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    // 0x88-0x8f
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    // 0x90-0x97
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    // 0x98-0x9f
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    // 0xa0
    None,
    // 0xa1-0xa7
    Some('\u{0e01}'),
    Some('\u{0e02}'),
    Some('\u{0e03}'),
    Some('\u{0e04}'),
    Some('\u{0e05}'),
    Some('\u{0e06}'),
    Some('\u{0e07}'),
    // 0xa8-0xaf
    Some('\u{0e08}'),
    Some('\u{0e09}'),
    Some('\u{0e0a}'),
    Some('\u{0e0b}'),
    Some('\u{0e0c}'),
    Some('\u{0e0d}'),
    Some('\u{0e0e}'),
    Some('\u{0e0f}'),
    // 0xb0-0xb7
    Some('\u{0e10}'),
    Some('\u{0e11}'),
    Some('\u{0e12}'),
    Some('\u{0e13}'),
    Some('\u{0e14}'),
    Some('\u{0e15}'),
    Some('\u{0e16}'),
    Some('\u{0e17}'),
    // 0xb8-0xbf
    Some('\u{0e18}'),
    Some('\u{0e19}'),
    Some('\u{0e1a}'),
    Some('\u{0e1b}'),
    Some('\u{0e1c}'),
    Some('\u{0e1d}'),
    Some('\u{0e1e}'),
    Some('\u{0e1f}'),
    // 0xc0-0xc7
    Some('\u{0e20}'),
    Some('\u{0e21}'),
    Some('\u{0e22}'),
    Some('\u{0e23}'),
    Some('\u{0e24}'),
    Some('\u{0e25}'),
    Some('\u{0e26}'),
    Some('\u{0e27}'),
    // 0xc8-0xcf
    Some('\u{0e28}'),
    Some('\u{0e29}'),
    Some('\u{0e2a}'),
    Some('\u{0e2b}'),
    Some('\u{0e2c}'),
    Some('\u{0e2d}'),
    Some('\u{0e2e}'),
    Some('\u{0e2f}'),
    // 0xd0-0xd7
    Some('\u{0e30}'),
    Some('\u{0e31}'),
    Some('\u{0e32}'),
    Some('\u{0e33}'),
    Some('\u{0e34}'),
    Some('\u{0e35}'),
    Some('\u{0e36}'),
    Some('\u{0e37}'),
    // 0xd8-0xdf
    Some('\u{0e38}'),
    Some('\u{0e39}'),
    Some('\u{0e3a}'),
    None,
    None,
    None,
    None,
    Some('\u{0e3f}'),
    // 0xe0-0xe7
    Some('\u{0e40}'),
    Some('\u{0e41}'),
    Some('\u{0e42}'),
    Some('\u{0e43}'),
    Some('\u{0e44}'),
    Some('\u{0e45}'),
    Some('\u{0e46}'),
    Some('\u{0e47}'),
    // 0xe8-0xef
    Some('\u{0e48}'),
    Some('\u{0e49}'),
    Some('\u{0e4a}'),
    Some('\u{0e4b}'),
    Some('\u{0e4c}'),
    Some('\u{0e4d}'),
    Some('\u{0e4e}'),
    Some('\u{0e4f}'),
    // 0xf0-0xf7
    Some('\u{0e50}'),
    Some('\u{0e51}'),
    Some('\u{0e52}'),
    Some('\u{0e53}'),
    Some('\u{0e54}'),
    Some('\u{0e55}'),
    Some('\u{0e56}'),
    Some('\u{0e57}'),
    // 0xf8-0xff
    Some('\u{0e58}'),
    Some('\u{0e59}'),
    Some('\u{0e5a}'),
    Some('\u{0e5b}'),
    None,
    None,
    None,
    None,
];

// ---------------------------------------------------------------------------
// Unicode → TIS-620 (standard encoding)
// uni_tis620_0_map_[96]: maps Unicode U+0E00..U+0E5F → TIS-620 byte.
// 0 (TH_ERR) means no mapping.
// ---------------------------------------------------------------------------
static UNI_TIS620_0: [u8; 96] = [
    // U+0E00
    0x00, // U+0E01-0E07
    0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, // U+0E08-0E0F
    0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, // U+0E10-0E17
    0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, // U+0E18-0E1F
    0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, // U+0E20-0E27
    0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, // U+0E28-0E2F
    0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, // U+0E30-0E37
    0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, // U+0E38-0E3F
    0xd8, 0xd9, 0xda, 0x00, 0x00, 0x00, 0x00, 0xdf, // U+0E40-0E47
    0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, // U+0E48-0E4F
    0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, // U+0E50-0E57
    0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, // U+0E58-0E5F
    0xf8, 0xf9, 0xfa, 0xfb, 0x00, 0x00, 0x00, 0x00,
];

// ---------------------------------------------------------------------------
// Mac Thai (tis620_1) → Unicode
// tis620_1_uni_map_[128]: maps byte (i + 0x80) → Unicode code point.
// ---------------------------------------------------------------------------
static TIS620_1_UNI: [Option<char>; 128] = [
    // 0x80-0x87
    Some('\u{00ab}'),
    Some('\u{00bb}'),
    Some('\u{2026}'),
    Some('\u{f88c}'),
    Some('\u{f88f}'),
    Some('\u{f892}'),
    Some('\u{f895}'),
    Some('\u{f898}'),
    // 0x88-0x8f
    Some('\u{f88b}'),
    Some('\u{f88e}'),
    Some('\u{f891}'),
    Some('\u{f894}'),
    Some('\u{f897}'),
    Some('\u{201c}'),
    Some('\u{201d}'),
    Some('\u{f899}'),
    // 0x90-0x97
    None,
    Some('\u{2022}'),
    Some('\u{f884}'),
    Some('\u{f889}'),
    Some('\u{f885}'),
    Some('\u{f886}'),
    Some('\u{f887}'),
    Some('\u{f888}'),
    // 0x98-0x9f
    Some('\u{f88a}'),
    Some('\u{f88d}'),
    Some('\u{f890}'),
    Some('\u{f893}'),
    Some('\u{f896}'),
    Some('\u{2018}'),
    Some('\u{2019}'),
    None,
    // 0xa0
    Some('\u{00a0}'),
    // 0xa1-0xa7
    Some('\u{0e01}'),
    Some('\u{0e02}'),
    Some('\u{0e03}'),
    Some('\u{0e04}'),
    Some('\u{0e05}'),
    Some('\u{0e06}'),
    Some('\u{0e07}'),
    // 0xa8-0xaf
    Some('\u{0e08}'),
    Some('\u{0e09}'),
    Some('\u{0e0a}'),
    Some('\u{0e0b}'),
    Some('\u{0e0c}'),
    Some('\u{0e0d}'),
    Some('\u{0e0e}'),
    Some('\u{0e0f}'),
    // 0xb0-0xb7
    Some('\u{0e10}'),
    Some('\u{0e11}'),
    Some('\u{0e12}'),
    Some('\u{0e13}'),
    Some('\u{0e14}'),
    Some('\u{0e15}'),
    Some('\u{0e16}'),
    Some('\u{0e17}'),
    // 0xb8-0xbf
    Some('\u{0e18}'),
    Some('\u{0e19}'),
    Some('\u{0e1a}'),
    Some('\u{0e1b}'),
    Some('\u{0e1c}'),
    Some('\u{0e1d}'),
    Some('\u{0e1e}'),
    Some('\u{0e1f}'),
    // 0xc0-0xc7
    Some('\u{0e20}'),
    Some('\u{0e21}'),
    Some('\u{0e22}'),
    Some('\u{0e23}'),
    Some('\u{0e24}'),
    Some('\u{0e25}'),
    Some('\u{0e26}'),
    Some('\u{0e27}'),
    // 0xc8-0xcf
    Some('\u{0e28}'),
    Some('\u{0e29}'),
    Some('\u{0e2a}'),
    Some('\u{0e2b}'),
    Some('\u{0e2c}'),
    Some('\u{0e2d}'),
    Some('\u{0e2e}'),
    Some('\u{0e2f}'),
    // 0xd0-0xd7
    Some('\u{0e30}'),
    Some('\u{0e31}'),
    Some('\u{0e32}'),
    Some('\u{0e33}'),
    Some('\u{0e34}'),
    Some('\u{0e35}'),
    Some('\u{0e36}'),
    Some('\u{0e37}'),
    // 0xd8-0xdf  (0xdb=FEFF BOM, 0xdc=200B ZWSP, 0xdd=2013 en-dash, 0xde=2014 em-dash, 0xdf=0E3F baht)
    Some('\u{0e38}'),
    Some('\u{0e39}'),
    Some('\u{0e3a}'),
    Some('\u{feff}'),
    Some('\u{200b}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    Some('\u{0e3f}'),
    // 0xe0-0xe7  (0xe6=2122 trade mark)
    Some('\u{0e40}'),
    Some('\u{0e41}'),
    Some('\u{0e42}'),
    Some('\u{0e43}'),
    Some('\u{0e44}'),
    Some('\u{0e45}'),
    Some('\u{0e46}'),
    Some('\u{0e47}'),
    // 0xe8-0xef  (0xee=2122 trade mark sign, 0xef=0E4F)
    Some('\u{0e48}'),
    Some('\u{0e49}'),
    Some('\u{0e4a}'),
    Some('\u{0e4b}'),
    Some('\u{0e4c}'),
    Some('\u{0e4d}'),
    Some('\u{2122}'),
    Some('\u{0e4f}'),
    // 0xf0-0xf7
    Some('\u{0e50}'),
    Some('\u{0e51}'),
    Some('\u{0e52}'),
    Some('\u{0e53}'),
    Some('\u{0e54}'),
    Some('\u{0e55}'),
    Some('\u{0e56}'),
    Some('\u{0e57}'),
    // 0xf8-0xff  (0xfa=00AE registered, 0xfb=00A9 copyright, 0xfc-0xff=None)
    Some('\u{0e58}'),
    Some('\u{0e59}'),
    Some('\u{00ae}'),
    Some('\u{00a9}'),
    None,
    None,
    None,
    None,
];

// ---------------------------------------------------------------------------
// Windows Thai (tis620_2) → Unicode
// tis620_2_uni_map_[128]: maps byte (i + 0x80) → Unicode code point.
// ---------------------------------------------------------------------------
static TIS620_2_UNI: [Option<char>; 128] = [
    // 0x80-0x87
    Some('\u{f700}'),
    Some('\u{f701}'),
    Some('\u{f702}'),
    Some('\u{f703}'),
    Some('\u{f704}'),
    Some('\u{2026}'),
    Some('\u{f705}'),
    Some('\u{f706}'),
    // 0x88-0x8f
    Some('\u{f707}'),
    Some('\u{f708}'),
    Some('\u{f709}'),
    Some('\u{f70a}'),
    Some('\u{f70b}'),
    Some('\u{f70c}'),
    Some('\u{f70d}'),
    Some('\u{f70e}'),
    // 0x90-0x97
    Some('\u{f70f}'),
    Some('\u{2018}'),
    Some('\u{2019}'),
    Some('\u{201c}'),
    Some('\u{201d}'),
    Some('\u{2022}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    // 0x98-0x9f
    Some('\u{f710}'),
    Some('\u{f711}'),
    Some('\u{f712}'),
    Some('\u{f713}'),
    Some('\u{f714}'),
    Some('\u{f715}'),
    Some('\u{f716}'),
    Some('\u{f717}'),
    // 0xa0
    Some('\u{00a0}'),
    // 0xa1-0xa7
    Some('\u{0e01}'),
    Some('\u{0e02}'),
    Some('\u{0e03}'),
    Some('\u{0e04}'),
    Some('\u{0e05}'),
    Some('\u{0e06}'),
    Some('\u{0e07}'),
    // 0xa8-0xaf
    Some('\u{0e08}'),
    Some('\u{0e09}'),
    Some('\u{0e0a}'),
    Some('\u{0e0b}'),
    Some('\u{0e0c}'),
    Some('\u{0e0d}'),
    Some('\u{0e0e}'),
    Some('\u{0e0f}'),
    // 0xb0-0xb7
    Some('\u{0e10}'),
    Some('\u{0e11}'),
    Some('\u{0e12}'),
    Some('\u{0e13}'),
    Some('\u{0e14}'),
    Some('\u{0e15}'),
    Some('\u{0e16}'),
    Some('\u{0e17}'),
    // 0xb8-0xbf
    Some('\u{0e18}'),
    Some('\u{0e19}'),
    Some('\u{0e1a}'),
    Some('\u{0e1b}'),
    Some('\u{0e1c}'),
    Some('\u{0e1d}'),
    Some('\u{0e1e}'),
    Some('\u{0e1f}'),
    // 0xc0-0xc7
    Some('\u{0e20}'),
    Some('\u{0e21}'),
    Some('\u{0e22}'),
    Some('\u{0e23}'),
    Some('\u{0e24}'),
    Some('\u{0e25}'),
    Some('\u{0e26}'),
    Some('\u{0e27}'),
    // 0xc8-0xcf
    Some('\u{0e28}'),
    Some('\u{0e29}'),
    Some('\u{0e2a}'),
    Some('\u{0e2b}'),
    Some('\u{0e2c}'),
    Some('\u{0e2d}'),
    Some('\u{0e2e}'),
    Some('\u{0e2f}'),
    // 0xd0-0xd7
    Some('\u{0e30}'),
    Some('\u{0e31}'),
    Some('\u{0e32}'),
    Some('\u{0e33}'),
    Some('\u{0e34}'),
    Some('\u{0e35}'),
    Some('\u{0e36}'),
    Some('\u{0e37}'),
    // 0xd8-0xdf  (0xdb-0xde = None, 0xdf = 0E3F)
    Some('\u{0e38}'),
    Some('\u{0e39}'),
    Some('\u{0e3a}'),
    None,
    None,
    None,
    None,
    Some('\u{0e3f}'),
    // 0xe0-0xe7
    Some('\u{0e40}'),
    Some('\u{0e41}'),
    Some('\u{0e42}'),
    Some('\u{0e43}'),
    Some('\u{0e44}'),
    Some('\u{0e45}'),
    Some('\u{0e46}'),
    Some('\u{0e47}'),
    // 0xe8-0xef
    Some('\u{0e48}'),
    Some('\u{0e49}'),
    Some('\u{0e4a}'),
    Some('\u{0e4b}'),
    Some('\u{0e4c}'),
    Some('\u{0e4d}'),
    Some('\u{0e4e}'),
    Some('\u{0e4f}'),
    // 0xf0-0xf7
    Some('\u{0e50}'),
    Some('\u{0e51}'),
    Some('\u{0e52}'),
    Some('\u{0e53}'),
    Some('\u{0e54}'),
    Some('\u{0e55}'),
    Some('\u{0e56}'),
    Some('\u{0e57}'),
    // 0xf8-0xff  (0xfb=F718, 0xfc=F719, 0xfd=F71A, 0xfe=None — wait: 0xf8-0xfb are Thai digits,
    // then 0xfc=F718, 0xfd=F719, 0xfe=F71A, 0xff=None)
    Some('\u{0e58}'),
    Some('\u{0e59}'),
    Some('\u{0e5a}'),
    Some('\u{0e5b}'),
    Some('\u{f718}'),
    Some('\u{f719}'),
    Some('\u{f71a}'),
    None,
];

// ---------------------------------------------------------------------------
// Public conversion functions
// ---------------------------------------------------------------------------

/// Convert a TIS-620 byte to its Unicode equivalent (standard encoding).
/// Returns `None` for bytes with no valid mapping.
pub fn th_tis2uni(c: u8) -> Option<char> {
    if c < 0x80 {
        // ASCII passthrough
        char::from_u32(c as u32)
    } else {
        TIS620_0_UNI[(c - 0x80) as usize]
    }
}

/// Convert a Unicode character to its TIS-620 byte (standard encoding).
/// Returns `None` if the character has no TIS-620 representation.
pub fn th_uni2tis(ch: char) -> Option<u8> {
    let u = ch as u32;
    if u < 0x80 {
        return Some(u as u8);
    }
    if u >= 0x0e00 && u <= 0x0e5f {
        let tis = UNI_TIS620_0[(u - 0x0e00) as usize];
        if tis != 0 {
            return Some(tis);
        }
    }
    None
}

/// Convert a Windows Thai (cp874) byte to its Unicode equivalent.
/// Returns `None` for bytes with no valid mapping.
pub fn th_winthai2uni(c: u8) -> Option<char> {
    if c < 0x80 {
        char::from_u32(c as u32)
    } else {
        TIS620_2_UNI[(c - 0x80) as usize]
    }
}

/// Convert a Mac Thai byte to its Unicode equivalent.
/// Returns `None` for bytes with no valid mapping.
pub fn th_macthai2uni(c: u8) -> Option<char> {
    if c < 0x80 {
        char::from_u32(c as u32)
    } else {
        TIS620_1_UNI[(c - 0x80) as usize]
    }
}

/// Convert a Unicode character to its Windows Thai (cp874) byte.
/// Returns `None` if no mapping exists.
pub fn th_uni2winthai(ch: char) -> Option<u8> {
    let u = ch as u32;
    if u < 0x80 {
        return Some(u as u8);
    }
    // Linear scan of the Windows Thai map
    for (i, &entry) in TIS620_2_UNI.iter().enumerate() {
        if entry == Some(ch) {
            return Some((i as u8).wrapping_add(0x80));
        }
    }
    None
}

/// Convert a Unicode character to its Mac Thai byte.
/// Returns `None` if no mapping exists.
pub fn th_uni2macthai(ch: char) -> Option<u8> {
    let u = ch as u32;
    if u < 0x80 {
        return Some(u as u8);
    }
    // Linear scan of the Mac Thai map
    for (i, &entry) in TIS620_1_UNI.iter().enumerate() {
        if entry == Some(ch) {
            return Some((i as u8).wrapping_add(0x80));
        }
    }
    None
}

/// Lazily convert a TIS-620 byte slice to Unicode characters.
/// Each byte yields `Some(char)` or `None` on mapping failure.
pub fn tis_to_unicode_str(s: &[u8]) -> impl Iterator<Item = Option<char>> + '_ {
    s.iter().map(|&b| th_tis2uni(b))
}

/// Lazily convert a UTF-8 `str` to TIS-620 bytes.
/// Each character yields `Some(u8)` or `None` on mapping failure.
pub fn unicode_str_to_tis(s: &str) -> impl Iterator<Item = Option<u8>> + '_ {
    s.chars().map(th_uni2tis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tis2uni_ko_kai() {
        assert_eq!(th_tis2uni(0xa1), Some('\u{0e01}'));
    }

    #[test]
    fn uni2tis_ko_kai() {
        assert_eq!(th_uni2tis('\u{0e01}'), Some(0xa1u8));
    }

    #[test]
    fn roundtrip_all_thai() {
        for tis in 0xa1u8..=0xfbu8 {
            if let Some(ch) = th_tis2uni(tis) {
                let back = th_uni2tis(ch);
                assert_eq!(back, Some(tis), "roundtrip failed for TIS 0x{:02x}", tis);
            }
        }
    }

    #[test]
    fn ascii_passthrough() {
        assert_eq!(th_tis2uni(0x41), Some('A'));
        assert_eq!(th_uni2tis('A'), Some(0x41u8));
    }

    #[test]
    fn unmapped_bytes_are_none() {
        assert_eq!(th_tis2uni(0x80), None);
        assert_eq!(th_tis2uni(0xa0), None);
        assert_eq!(th_tis2uni(0xdb), None);
    }

    #[test]
    fn tis2uni_symbol_baht() {
        assert_eq!(th_tis2uni(0xdf), Some('\u{0e3f}'));
    }

    #[test]
    fn uni2tis_no_mapping() {
        assert_eq!(th_uni2tis('\u{0e00}'), None); // no TIS-620 for U+0E00
        assert_eq!(th_uni2tis('\u{4e2d}'), None); // CJK character
    }

    #[test]
    fn mac_thai_low_bytes() {
        assert_eq!(th_macthai2uni(0x80), Some('\u{00ab}')); // LEFT-POINTING DOUBLE ANGLE QUOTATION
        assert_eq!(th_macthai2uni(0x81), Some('\u{00bb}'));
    }

    #[test]
    fn win_thai_low_bytes() {
        assert_eq!(th_winthai2uni(0x80), Some('\u{f700}'));
        assert_eq!(th_winthai2uni(0x85), Some('\u{2026}')); // HORIZONTAL ELLIPSIS
    }

    #[test]
    fn mac_thai_ko_kai() {
        assert_eq!(th_macthai2uni(0xa1), Some('\u{0e01}'));
    }

    #[test]
    fn win_thai_ko_kai() {
        assert_eq!(th_winthai2uni(0xa1), Some('\u{0e01}'));
    }

    #[test]
    fn uni2winthai_roundtrip() {
        assert_eq!(th_uni2winthai('\u{f700}'), Some(0x80u8));
        assert_eq!(th_uni2winthai('\u{0e01}'), Some(0xa1u8));
    }

    #[test]
    fn uni2macthai_roundtrip() {
        assert_eq!(th_uni2macthai('\u{00ab}'), Some(0x80u8));
        assert_eq!(th_uni2macthai('\u{0e01}'), Some(0xa1u8));
    }

    #[test]
    fn iterator_tis_to_unicode() {
        let tis: &[u8] = &[0xa1, 0xa2, 0xa3];
        let uni: Vec<Option<char>> = tis_to_unicode_str(tis).collect();
        assert_eq!(uni, vec![Some('\u{0e01}'), Some('\u{0e02}'), Some('\u{0e03}'),]);
    }

    #[test]
    fn iterator_unicode_to_tis() {
        let s = "\u{0e01}\u{0e02}\u{0e03}";
        let tis: Vec<Option<u8>> = unicode_str_to_tis(s).collect();
        assert_eq!(tis, vec![Some(0xa1), Some(0xa2), Some(0xa3)]);
    }
}
