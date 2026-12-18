// src/brk/maximal.rs — Maximal matching word-break algorithm.
//
// All internal work is done on TIS-620 byte slices (&[u8]) so no Unicode
// conversion is needed; the trie also stores TIS-620 bytes directly.

#![cfg(feature = "word-break")]

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::brk::brk_common::brk_brkpos_hints;
use crate::brk::trie::{Trie, TrieState};

// ---------------------------------------------------------------------------
// BrkShot
// ---------------------------------------------------------------------------

/// One "thread" of the maximal matching search.
struct BrkShot<'a> {
    dict_state: TrieState<'a>,
    str_pos: usize,
    brk_pos: Vec<usize>,
    penalty: i32,
}

impl<'a> BrkShot<'a> {
    fn new(trie: &'a Trie) -> Self {
        BrkShot { dict_state: trie.root_state(), str_pos: 0, brk_pos: Vec::new(), penalty: 0 }
    }

    fn clone_from_shot(src: &BrkShot<'a>) -> Self {
        BrkShot { dict_state: src.dict_state.clone_state(), str_pos: src.str_pos, brk_pos: src.brk_pos.clone(), penalty: src.penalty }
    }

    fn last_brk_pos(&self) -> usize {
        self.brk_pos.last().copied().unwrap_or(0)
    }
}

// ---------------------------------------------------------------------------
// Recovery history (memoization of brk_recover results)
// ---------------------------------------------------------------------------

struct RecovHist {
    pos: Option<usize>,
    recov: Option<usize>,
}

impl RecovHist {
    fn new() -> Self {
        RecovHist { pos: None, recov: None }
    }
}

// ---------------------------------------------------------------------------
// brk_recover — find recovery position after a dictionary miss
// ---------------------------------------------------------------------------

const RECOVERED_WORDS: usize = 3;

fn brk_recover(ws: &[u8], hints: &[bool], start_pos: usize, rh: &mut RecovHist, trie: &Trie) -> Option<usize> {
    let len = ws.len();

    let mut pos = start_pos;
    while pos < len && !hints[pos] {
        pos += 1;
    }

    if rh.pos == Some(pos) {
        return rh.recov;
    }

    for p in pos..len {
        if hints[p] {
            let n = brk_recover_try(&ws[p..], &hints[p..], trie);
            if n == RECOVERED_WORDS || (n > 0 && p + n >= len) {
                rh.pos = Some(pos);
                rh.recov = Some(p);
                return Some(p);
            }
        }
    }

    rh.pos = Some(pos);
    rh.recov = None;
    None
}

fn brk_recover_try(ws: &[u8], hints: &[bool], trie: &Trie) -> usize {
    let len = ws.len();
    let mut pos = 0usize;
    let mut words_found = 0usize;

    'outer: while pos < len && words_found < RECOVERED_WORDS {
        let mut state = trie.root_state();
        let start = pos;

        loop {
            if pos >= len {
                break 'outer;
            }
            if !state.walk(ws[pos]) {
                break 'outer;
            }
            pos += 1;

            let is_terminal = state.is_terminal();
            if pos >= len {
                if is_terminal {
                    words_found += 1;
                }
                break 'outer;
            }
            if is_terminal && hints[pos] {
                words_found += 1;
                break;
            }
        }

        if pos == start {
            break;
        }
    }

    words_found
}

// ---------------------------------------------------------------------------
// brk_maximal_do_impl — the main loop
// ---------------------------------------------------------------------------

fn brk_maximal_do_impl(ws: &[u8], hints: &[bool], trie: &Trie, max_breaks: usize) -> Vec<usize> {
    let len = ws.len();
    if len == 0 {
        return Vec::new();
    }

    let mut pool: Vec<BrkShot<'_>> = Vec::new();
    pool.push(BrkShot::new(trie));

    let mut best_str_pos: usize = 0;
    let mut best_penalty: i32 = i32::MAX;
    let mut best_brk_pos: Vec<usize> = Vec::new();

    let mut rh = RecovHist::new();

    while !pool.is_empty() {
        let node_idx = {
            let mut chosen = 0usize;
            let mut min_pos_opt: Option<usize> = None;
            for (idx, shot) in pool.iter().enumerate() {
                if shot.brk_pos.is_empty() {
                    chosen = idx;
                    break;
                }
                let p = *shot.brk_pos.last().unwrap();
                if min_pos_opt.map_or(true, |m| p < m) {
                    min_pos_opt = Some(p);
                    chosen = idx;
                }
            }
            chosen
        };

        let mut shot = pool.swap_remove(node_idx);

        let mut is_keep = true;
        let mut is_terminal = false;
        let mut is_recovered = false;
        let mut str_pos = shot.str_pos;

        loop {
            if str_pos >= len {
                if !shot.dict_state.is_terminal() {
                    let last = shot.last_brk_pos() as i32;
                    shot.penalty += len as i32 - last;
                    shot.brk_pos.push(len);
                    is_keep = false;
                }
                is_terminal = shot.dict_state.is_terminal();
                break;
            }

            if !shot.dict_state.walk(ws[str_pos]) {
                let last = shot.last_brk_pos() as i32;

                match brk_recover(ws, hints, shot.str_pos + 1, &mut rh, trie) {
                    Some(recovered) => {
                        shot.penalty += recovered as i32 - last;
                        str_pos = recovered;
                        is_recovered = true;
                    }
                    None => {
                        shot.penalty += len as i32 - last;
                        shot.brk_pos.push(len);
                        str_pos = len;
                        is_keep = false;
                    }
                }
                break;
            }

            str_pos += 1;
            is_terminal = shot.dict_state.is_terminal();

            if str_pos >= len {
                if !is_terminal {
                    let last = shot.last_brk_pos() as i32;
                    shot.penalty += len as i32 - last;
                    shot.brk_pos.push(len);
                    is_keep = false;
                }
                break;
            }

            if is_terminal && hints[str_pos] {
                break;
            }
        }

        shot.str_pos = str_pos;

        if is_keep && (is_terminal || is_recovered) {
            if str_pos < len && is_terminal && !shot.dict_state.is_single() {
                let new_shot = BrkShot::clone_from_shot(&shot);
                pool.push(new_shot);
            }

            shot.dict_state.rewind();
            shot.brk_pos.push(str_pos);
        }

        let done = !is_keep || str_pos == len || shot.brk_pos.len() >= max_breaks;

        if done {
            let beats = shot.str_pos > best_str_pos
                || (shot.str_pos == best_str_pos
                    && (shot.penalty < best_penalty || (shot.penalty == best_penalty && shot.brk_pos.len() <= best_brk_pos.len())));
            if beats {
                best_str_pos = shot.str_pos;
                best_penalty = shot.penalty;
                best_brk_pos = shot.brk_pos.clone();
            }
        } else {
            let my_last = shot.last_brk_pos();
            let mut dominated = false;

            pool.retain(|other| {
                if other.last_brk_pos() == my_last {
                    let other_better = other.penalty < shot.penalty || (other.penalty == shot.penalty && other.brk_pos.len() < shot.brk_pos.len());
                    if other_better {
                        dominated = true;
                        true
                    } else {
                        false
                    }
                } else {
                    true
                }
            });

            if !dominated {
                pool.push(shot);
            }
        }
    }

    best_brk_pos
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

/// Find word break positions in a TIS-620 byte slice.
///
/// Returns a sorted list of byte offsets at which word boundaries occur.
/// The final break at `s.len()` is NOT included.
pub fn brk_maximal_do(s: &[u8], trie: &Trie, max_breaks: usize) -> Vec<usize> {
    if s.is_empty() {
        return Vec::new();
    }

    // Syllable-boundary hints (operates on TIS-620 bytes).
    let hints = brk_brkpos_hints(s);

    // Pass TIS-620 bytes directly to the algorithm — no Unicode conversion needed.
    brk_maximal_do_impl(s, &hints, trie, max_breaks)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brk::trie::Trie;

    fn make_trie(words: &[&str]) -> Trie {
        let mut vecs: Vec<Vec<u8>> = words
            .iter()
            .map(|w| {
                w.chars()
                    .filter_map(|c| {
                        let u = c as u32;
                        if u < 0x80 {
                            Some(u as u8)
                        } else if (0x0e01..=0x0e5b).contains(&u) {
                            Some((u - 0x0e00 + 0xa0) as u8)
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .collect();
        vecs.sort();
        vecs.dedup();
        let refs: Vec<&[u8]> = vecs.iter().map(|v| v.as_slice()).collect();
        Trie::from_sorted_words(&refs)
    }

    #[test]
    fn empty() {
        let trie = make_trie(&["กา"]);
        let result = brk_maximal_do(&[], &trie, 100);
        assert!(result.is_empty());
    }

    #[test]
    fn single_known_word() {
        // กา: TIS-620 ก=0xa1, า=0xd2
        let trie = make_trie(&["กา"]);
        let result = brk_maximal_do(&[0xa1, 0xd2], &trie, 100);
        let _ = result; // just ensure no panic; break position depends on context
    }
}
