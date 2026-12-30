use super::*;

#[derive(Debug, Error)]
pub enum Lz78HuffmanError {
    #[error("non-ascii input")]
    NonAsciiInput,
    #[error("invalid magic")]
    InvalidMagic,
    #[error("unsupported version")]
    UnsupportedVersion,
    #[error("truncated stream")]
    Truncated,
    #[error("inner huffman error: {0}")]
    Huffman(String),
    #[error("decode error")]
    DecodeError,
}

pub(super) const LZ78H_MAGIC: &[u8; 3] = b"LZH";
pub(super) const LZ78H_VERSION: u8 = 0x01;

/// Format:
/// MAGIC(3) VERSION(1) FLAGS(1) PAIRS(u32)
///   Huffman-char-section: <HUF stream bytes length u32> <HUF bytes>
///   Index gamma section: <payload bytes> <pad(1B)>
pub fn lz78_huffman_encode_to_bytes(input: &str) -> Result<Vec<u8>, Lz78HuffmanError> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    for c in input.chars() {
        if (c as u32) > 0x7F {
            return Err(Lz78HuffmanError::NonAsciiInput);
        }
    }
    let symbols: Symbols = input.chars().collect();
    let code = Lz78Code::encode_internal(&symbols);
    // char sequence (preserve emitted order)
    let chars: String = code.iter().map(|&(_, c)| c).collect();
    let huf_bytes =
        huffman_encode_to_bytes(&chars).map_err(|e| Lz78HuffmanError::Huffman(e.to_string()))?;
    // gamma encode indices
    let mut bits: Vec<u8> = Vec::new();
    for &(idx, _) in &code {
        let val = (idx as u64) + 1;
        let gamma = crate::elias::elias_gamma_encode(val);
        bits.extend_from_slice(&gamma);
    }
    // pack bits
    let mut payload: Vec<u8> = Vec::new();
    let mut cur = 0u8;
    let mut filled = 0u8;
    for &b in &bits {
        cur = (cur << 1) | b;
        filled += 1;
        if filled == 8 {
            payload.push(cur);
            cur = 0;
            filled = 0;
        }
    }
    let pad = if filled == 0 {
        0
    } else {
        let p = 8 - filled;
        cur <<= p;
        payload.push(cur);
        p
    };
    let mut out = Vec::new();
    out.extend_from_slice(LZ78H_MAGIC);
    out.push(LZ78H_VERSION);
    out.push(0);
    out.extend_from_slice(&(code.len() as u32).to_be_bytes());
    out.extend_from_slice(&(huf_bytes.len() as u32).to_be_bytes());
    out.extend_from_slice(&huf_bytes);
    out.extend_from_slice(&payload);
    out.push(pad as u8);
    Ok(out)
}

pub fn lz78_huffman_decode_from_bytes(data: &[u8]) -> Result<String, Lz78HuffmanError> {
    if data.is_empty() {
        return Ok(String::new());
    }
    if data.len() < 3 + 1 + 1 + 4 + 4 {
        return Err(Lz78HuffmanError::Truncated);
    }
    if &data[0..3] != LZ78H_MAGIC {
        return Err(Lz78HuffmanError::InvalidMagic);
    }
    if data[3] != LZ78H_VERSION {
        return Err(Lz78HuffmanError::UnsupportedVersion);
    }
    let _flags = data[4];
    let pairs = u32::from_be_bytes([data[5], data[6], data[7], data[8]]) as usize;
    let hlen = u32::from_be_bytes([data[9], data[10], data[11], data[12]]) as usize;
    let expect_min = 13 + hlen + 1;
    if data.len() < expect_min {
        return Err(Lz78HuffmanError::Truncated);
    }
    let huf_bytes = &data[13..13 + hlen];
    let pad = *data.last().unwrap();
    if pad > 7 {
        return Err(Lz78HuffmanError::Truncated);
    }
    let payload = &data[13 + hlen..data.len() - 1];
    // decode chars via huffman (we don't know length yet -> infer from pairs)
    let chars_str = huffman_decode_from_bytes(huf_bytes)
        .map_err(|e| Lz78HuffmanError::Huffman(e.to_string()))?;
    if chars_str.len() != pairs {
        return Err(Lz78HuffmanError::DecodeError);
    }
    // decode indices gamma
    let total_bits = payload.len() * 8 - (pad as usize);
    let mut idx_bit = 0usize;
    let mut indices: Vec<usize> = Vec::with_capacity(pairs);
    for _ in 0..pairs {
        // gamma decode val (>=1)
        let start = idx_bit;
        let mut zeros = 0usize;
        while start + zeros < total_bits {
            let bit = (payload[(start + zeros) / 8] >> (7 - ((start + zeros) % 8))) & 1;
            if bit == 0 {
                zeros += 1;
            } else {
                break;
            }
        }
        let mut cur_pos = start + zeros;
        if cur_pos >= total_bits {
            return Err(Lz78HuffmanError::Truncated);
        }
        let mut val: u64 = 0;
        for _ in 0..(zeros + 1) {
            if cur_pos >= total_bits {
                return Err(Lz78HuffmanError::Truncated);
            }
            let bit = (payload[cur_pos / 8] >> (7 - (cur_pos % 8))) & 1;
            cur_pos += 1;
            val = (val << 1) | bit as u64;
        }
        let index = (val - 1) as usize;
        idx_bit = cur_pos;
        indices.push(index);
    }
    if indices.len() != pairs {
        return Err(Lz78HuffmanError::DecodeError);
    }
    // reconstruct internal pairs
    let mut internal: InternalCodeWords = Vec::with_capacity(pairs);
    for i in 0..pairs {
        internal.push((indices[i], chars_str.as_bytes()[i] as char));
    }
    Lz78Code::decode_internal_safe(&internal)
        .map(|syms| syms.into_iter().collect())
        .map_err(|_| Lz78HuffmanError::DecodeError)
}
