// src/brk/trie.rs — Arena-based trie for Thai word lookup.
//
// Each node stores a sorted Vec<(u8, u32)> of (TIS-620 byte, child node index)
// pairs.  Walk is O(log degree) with zero allocation.  Degree for Thai words
// is typically 2–15, so binary search is 1–4 comparisons.

#![cfg(feature = "word-break")]

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

// ---------------------------------------------------------------------------
// TrieNode
// ---------------------------------------------------------------------------

struct TrieNode {
    /// Sorted child edges: (TIS-620 byte, index into Trie::nodes).
    children: Vec<(u8, u32)>,
    /// True when this node is the end of a dictionary word.
    is_terminal: bool,
}

// ---------------------------------------------------------------------------
// Trie
// ---------------------------------------------------------------------------

/// Read-only arena trie over TIS-620–encoded dictionary words.
pub struct Trie {
    /// Arena of nodes; index 0 is always the root.
    nodes: Vec<TrieNode>,
}

impl Trie {
    /// Build a trie from a pre-sorted slice of TIS-620 word byte slices.
    ///
    /// Words must be sorted and deduplicated (as `build.rs` guarantees).
    pub fn from_sorted_words(words: &[&[u8]]) -> Self {
        let mut nodes = vec![TrieNode { children: Vec::new(), is_terminal: false }];

        for word in words {
            let mut idx = 0u32;
            for &byte in *word {
                let children = &nodes[idx as usize].children;
                match children.binary_search_by_key(&byte, |&(k, _)| k) {
                    Ok(i) => idx = nodes[idx as usize].children[i].1,
                    Err(i) => {
                        let new_idx = nodes.len() as u32;
                        nodes[idx as usize].children.insert(i, (byte, new_idx));
                        nodes.push(TrieNode { children: Vec::new(), is_terminal: false });
                        idx = new_idx;
                    }
                }
            }
            nodes[idx as usize].is_terminal = true;
        }

        Self { nodes }
    }

    /// Return a traversal state positioned at the root.
    pub fn root_state(&self) -> TrieState<'_> {
        TrieState { trie: self, node: 0 }
    }
}

// ---------------------------------------------------------------------------
// TrieState
// ---------------------------------------------------------------------------

/// Mutable traversal cursor within a [`Trie`].
///
/// Just two words of data (reference + u32 node index) — cloning is free.
#[derive(Clone)]
pub struct TrieState<'a> {
    trie: &'a Trie,
    node: u32,
}

impl<'a> TrieState<'a> {
    /// Advance one step by consuming TIS-620 byte `c`.
    ///
    /// Returns `true` if the character exists as an edge from the current node,
    /// `false` if no such edge exists (state is unchanged on failure).
    pub fn walk(&mut self, c: u8) -> bool {
        let children = &self.trie.nodes[self.node as usize].children;
        match children.binary_search_by_key(&c, |&(k, _)| k) {
            Ok(i) => {
                self.node = children[i].1;
                true
            }
            Err(_) => false,
        }
    }

    /// Returns `true` if the current position is the end of a dictionary word.
    #[inline]
    pub fn is_terminal(&self) -> bool {
        self.trie.nodes[self.node as usize].is_terminal
    }

    /// Returns `true` when the current node has no children (no word can
    /// extend the current prefix further).  Used by the maximal-matching
    /// algorithm to skip forking when there is nothing to fork into.
    #[inline]
    pub fn is_single(&self) -> bool {
        self.trie.nodes[self.node as usize].children.is_empty()
    }

    /// Reset to the root node (start of a new word lookup).
    #[inline]
    pub fn rewind(&mut self) {
        self.node = 0;
    }

    /// Return an independent clone of this state.
    pub fn clone_state(&self) -> TrieState<'a> {
        self.clone()
    }

    /// Overwrite this state from `src`.
    pub fn copy_from(&mut self, src: &TrieState<'a>) {
        self.trie = src.trie;
        self.node = src.node;
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Build a test trie from UTF-8 Thai strings, converting to TIS-620.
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
    fn walk_and_terminal() {
        // กา and กาว in TIS-620: ก=0xa1, า=0xd2, ว=0xc7
        let trie = make_trie(&["กา", "กาว", "ก้าว"]);
        let mut s = trie.root_state();
        assert!(s.walk(0xa1)); // ก
        assert!(!s.is_terminal());
        assert!(s.walk(0xd2)); // า
        assert!(s.is_terminal()); // "กา" is a word
        assert!(s.walk(0xc7)); // ว
        assert!(s.is_terminal()); // "กาว" is a word
    }

    #[test]
    fn walk_no_match() {
        let trie = make_trie(&["กา"]);
        let mut s = trie.root_state();
        assert!(s.walk(0xa1)); // ก
        assert!(!s.walk(0xa2)); // ข — not in any word
    }

    #[test]
    fn rewind() {
        let trie = make_trie(&["กา", "ข้าว"]);
        let mut s = trie.root_state();
        s.walk(0xa1); // ก
        s.walk(0xd2); // า
        assert!(s.is_terminal());
        s.rewind();
        assert!(!s.is_terminal());
        assert!(s.walk(0xa2)); // ข
    }

    #[test]
    fn is_single_leaf() {
        // After walking to a leaf terminal with no children, is_single = true.
        let trie = make_trie(&["กา"]);
        let mut s = trie.root_state();
        s.walk(0xa1);
        s.walk(0xd2);
        assert!(s.is_terminal());
        assert!(s.is_single()); // no children after กา
    }

    #[test]
    fn not_single_has_children() {
        // กา has extension กาว, so its node has children.
        let trie = make_trie(&["กา", "กาว"]);
        let mut s = trie.root_state();
        s.walk(0xa1);
        s.walk(0xd2);
        assert!(s.is_terminal());
        assert!(!s.is_single()); // กาว extends further
    }

    #[test]
    fn copy_from() {
        let trie = make_trie(&["กา", "กาว"]);
        let mut s1 = trie.root_state();
        s1.walk(0xa1);
        s1.walk(0xd2);

        let mut s2 = trie.root_state();
        s2.copy_from(&s1);
        assert!(s2.is_terminal()); // s2 now at กา
    }
}
