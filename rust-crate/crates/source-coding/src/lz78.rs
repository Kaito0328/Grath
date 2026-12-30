use std::collections::HashMap;

use crate::huffman::{huffman_decode_from_bytes, huffman_encode_to_bytes};
use crate::{CodeWords, Symbols};
use strum_macros::AsRefStr;
use thiserror::Error;

pub type InternalCodeWord = (usize, char); // (index, next_char)
pub type InternalCodeWords = Vec<InternalCodeWord>;

#[derive(Debug, Clone)]
pub struct Lz78Code;

impl Lz78Code {
    pub fn encode_internal(input: &Symbols) -> InternalCodeWords {
        let mut dict: HashMap<String, usize> = HashMap::new();
        dict.insert(String::new(), 0);
        let mut next_index = 1usize;
        let mut w = String::new();
        let mut out: InternalCodeWords = Vec::new();
        for &c in input {
            let mut wc = w.clone();
            wc.push(c);
            if dict.contains_key(&wc) {
                w = wc;
            } else {
                let idx = *dict.get(&w).unwrap();
                out.push((idx, c));
                dict.insert(wc, next_index);
                next_index += 1;
                w.clear();
            }
        }
        if !w.is_empty() {
            out.push((*dict.get(&w).unwrap(), '\0'));
        }
        out
    }

    pub fn decode_internal(code: &InternalCodeWords) -> Symbols {
        // 元の実装は dict[idx] を直接参照し、壊れたストリームで panic し得た。
        // wasm から呼ばれた際に UI ごとクラッシュしないよう、境界外参照を検出したら
        // そこで打ち切って部分結果を返す（または空を返す）。
        let mut dict: Vec<String> = vec![String::new()];
        let mut out = String::new();
        for &(idx, c) in code {
            if idx >= dict.len() {
                break;
            }
            let mut s = dict[idx].clone();
            if c != '\0' {
                s.push(c);
            }
            out.push_str(&s);
            dict.push(s);
        }
        out.chars().collect()
    }

    /// Safe variant used by external bitstream decoders. Returns Err on invalid index
    /// instead of panicking with an out-of-bounds access. (Malformed / corrupted stream.)
    pub fn decode_internal_safe(code: &InternalCodeWords) -> Result<Symbols, ()> {
        let mut dict: Vec<String> = vec![String::new()];
        let mut out = String::new();
        for &(idx, c) in code {
            if idx >= dict.len() {
                return Err(());
            }
            let mut s = dict[idx].clone();
            if c != '\0' {
                s.push(c);
            }
            out.push_str(&s);
            dict.push(s);
        }
        Ok(out.chars().collect())
    }

    // simple bit packing: prefix each pair with fixed-width for index inferred from growth
    pub fn encode(&self, input: &Symbols) -> CodeWords {
        let internal = Self::encode_internal(input);
        if internal.is_empty() {
            return vec![];
        }
        let max_index = internal.len() + 1; // approximate
        let mut bits = 0usize;
        let mut tmp = max_index;
        while tmp > 0 {
            bits += 1;
            tmp >>= 1;
        }
        let mut out: CodeWords = Vec::new();
        for &(idx, c) in &internal {
            for i in (0..bits).rev() {
                out.push(((idx >> i) & 1) as u8);
            }
            let b = c as u32 as u8; // ASCII assumed
            for i in (0..8).rev() {
                out.push(((b >> i) & 1) as u8);
            }
        }
        out
    }

    pub fn decode(&self, _length: usize, bits: &CodeWords) -> Symbols {
        // Not robust without explicit header; provide simple heuristic assuming 8-bit chars and remaining bits for index
        let n = bits.len();
        if n == 0 {
            return vec![];
        }
        // assume index width is 8 for simplicity
        let idx_bits = 8usize;
        let pair_bits = idx_bits + 8;
        let mut code: InternalCodeWords = Vec::new();
        let mut i = 0;
        while i + pair_bits <= n {
            let mut idx = 0usize;
            for _ in 0..idx_bits {
                idx = (idx << 1) | (bits[i] as usize);
                i += 1;
            }
            let mut b = 0u8;
            for _ in 0..8 {
                b = (b << 1) | bits[i];
                i += 1;
            }
            code.push((idx, b as char));
        }
        // 壊れたストリームでも panic しないよう安全版にフォールバック
        match Self::decode_internal_safe(&code) {
            Ok(syms) => syms,
            Err(()) => Vec::new(),
        }
    }
}

// ---------------- Self-contained byte stream formats ----------------

#[derive(Debug, Error, AsRefStr)]
pub enum Lz78BitstreamError {
    #[error("non-ascii input")]
    NonAsciiInput,
    #[error("truncated stream")]
    Truncated,
    #[error("invalid magic")]
    InvalidMagic,
    #[error("unsupported version")]
    UnsupportedVersion,
    #[error("decode error")]
    DecodeError,
}

const LZ78_MAGIC: &[u8; 3] = b"LZ8"; // fixed-width variant
const LZ78_VERSION: u8 = 0x01;

/// Fixed-width (index:u32 BE, char:u8) pairs after header.
/// Header: MAGIC(3) VERSION(1) FLAGS(1) PAIRS(u32 BE)
pub fn lz78_encode_to_bytes(input: &str) -> Result<Vec<u8>, Lz78BitstreamError> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    for c in input.chars() {
        if (c as u32) > 0x7F {
            return Err(Lz78BitstreamError::NonAsciiInput);
        }
    }
    let symbols: Symbols = input.chars().collect();
    let code = Lz78Code::encode_internal(&symbols);
    let mut out = Vec::new();
    out.extend_from_slice(LZ78_MAGIC);
    out.push(LZ78_VERSION);
    out.push(0); // flags
    out.extend_from_slice(&(code.len() as u32).to_be_bytes());
    for &(idx, ch) in &code {
        out.extend_from_slice(&(idx as u32).to_be_bytes());
        out.push(ch as u8);
    }
    Ok(out)
}

pub fn lz78_decode_from_bytes(data: &[u8]) -> Result<String, Lz78BitstreamError> {
    if data.is_empty() {
        return Ok(String::new());
    }
    if data.len() < 3 + 1 + 1 + 4 {
        return Err(Lz78BitstreamError::Truncated);
    }
    if &data[0..3] != LZ78_MAGIC {
        return Err(Lz78BitstreamError::InvalidMagic);
    }
    if data[3] != LZ78_VERSION {
        return Err(Lz78BitstreamError::UnsupportedVersion);
    }
    let _flags = data[4];
    let pairs = u32::from_be_bytes([data[5], data[6], data[7], data[8]]) as usize;
    let need = 9 + pairs * (4 + 1);
    if data.len() < need {
        return Err(Lz78BitstreamError::Truncated);
    }
    let mut internal: InternalCodeWords = Vec::with_capacity(pairs);
    let mut off = 9;
    for _ in 0..pairs {
        let idx =
            u32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]) as usize;
        off += 4;
        let ch = data[off] as char;
        off += 1;
        internal.push((idx, ch));
    }
    Lz78Code::decode_internal_safe(&internal)
        .map(|syms| syms.into_iter().collect())
        .map_err(|_| Lz78BitstreamError::DecodeError)
}

// -------------- Variable-length (gamma-coded index) format --------------

mod variable_width;
pub use variable_width::*;
mod huffman;
pub use huffman::*;
