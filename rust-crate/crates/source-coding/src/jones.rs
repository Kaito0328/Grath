use std::collections::HashMap;

use crate::{Alphabet, CodeWords, Symbol, SymbolPr, Symbols};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct JonesCode {
    pub alphabet: Alphabet,
    pub cum: HashMap<Symbol, (u64, u64)>, // cumulative integer range [l, r)
    pub total: u64,
}

impl JonesCode {
    // Build integerized cumulative ranges using denominator `total` (power of two suggested); ensure non-zero widths and total coverage.
    pub fn from_symbol_pr(pr: &SymbolPr, total: u64) -> Self {
        let mut raw: Vec<(Symbol, u64)> = Vec::new();
        let mut sum_w = 0u64;
        for &s in &pr.alphabet {
            let p = pr.s_to_prs.get(&s).cloned().unwrap_or(0.0).max(0.0);
            let mut w = (p * total as f64).round() as u64;
            if w == 0 {
                w = 1;
            }
            raw.push((s, w));
            sum_w += w;
        }
        // Adjust if overflow or deficit
        if sum_w > total {
            // reduce largest weights (cyclic)
            let mut i = 0;
            while sum_w > total {
                if raw[i].1 > 1 {
                    raw[i].1 -= 1;
                    sum_w -= 1;
                }
                i = (i + 1) % raw.len();
            }
        } else if sum_w < total {
            let mut i = 0;
            while sum_w < total {
                raw[i].1 += 1;
                sum_w += 1;
                i = (i + 1) % raw.len();
            }
        }
        let mut cum = HashMap::new();
        let mut acc = 0u64;
        for (s, w) in &raw {
            let l = acc;
            let r = l + *w;
            cum.insert(*s, (l, r));
            acc = r;
        }
        Self {
            alphabet: pr.alphabet.clone(),
            cum,
            total,
        }
    }

    /// High-precision (64-bit) arithmetic-style integer interval coding.
    /// Always returns exactly 64 bits as codeword.
    pub fn encode(&self, symbols: &Symbols) -> CodeWords {
        const PREC_BITS: u32 = 64;
        let full_high: u128 = (1u128 << PREC_BITS) - 1;
        let mut low: u128 = 0;
        let mut high: u128 = full_high;
        let total_u128 = self.total as u128;
        for &s in symbols {
            let (ls, rs) = self.cum.get(&s).copied().unwrap_or((0, 1));
            let range = high - low + 1; // inclusive range
            let ls_u = ls as u128;
            let rs_u = rs as u128;
            let new_low = low + (range * ls_u) / total_u128;
            let new_high = low + (range * rs_u) / total_u128 - 1;
            low = new_low;
            high = new_high;
        }
        let mid = (low + high) / 2; // representative code value
                                    // output 64 bits MSB-first
        let mut bits = Vec::with_capacity(PREC_BITS as usize);
        for i in (0..PREC_BITS).rev() {
            bits.push(((mid >> i) & 1) as u8);
        }
        bits
    }

    pub fn decode(&self, length: usize, bits: &CodeWords) -> Symbols {
        if length == 0 {
            return Vec::new();
        }
        const PREC_BITS: u32 = 64;
        let mut code: u128 = 0;
        for &b in bits {
            code = (code << 1) | (b as u128);
        }
        // If fewer than 64 bits provided, left shift into 64-bit space
        if bits.len() < PREC_BITS as usize {
            code <<= (PREC_BITS as usize - bits.len()) as u32;
        }
        let mut low: u128 = 0;
        let mut high: u128 = (1u128 << PREC_BITS) - 1;
        let total_u128 = self.total as u128;
        let mut out = Vec::with_capacity(length);
        for _ in 0..length {
            let range = high - low + 1;
            let offset = code - low;
            // scaled = floor(((offset+1)*total -1)/range)
            let scaled = (((offset + 1) * total_u128) - 1) / range;
            // find symbol
            let mut found = self.alphabet[0];
            for &s in &self.alphabet {
                let (ls, rs) = self.cum[&s];
                if (ls as u128) <= scaled && scaled < (rs as u128) {
                    found = s;
                    break;
                }
            }
            out.push(found);
            let (ls, rs) = self.cum[&found];
            let ls_u = ls as u128;
            let rs_u = rs as u128;
            let new_low = low + (range * ls_u) / total_u128;
            let new_high = low + (range * rs_u) / total_u128 - 1;
            low = new_low;
            high = new_high;
        }
        out
    }
}

// ---------------- Self-contained bitstream (Jones integer range coding) ----------------

mod bitstream;
pub use bitstream::*;
