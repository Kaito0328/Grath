use super::*;

#[derive(Debug, Error)]
pub enum Lz78VarBitstreamError {
    #[error("non-ascii input")]
    NonAsciiInput,
    #[error("invalid magic")]
    InvalidMagic,
    #[error("unsupported version")]
    UnsupportedVersion,
    #[error("truncated stream")]
    Truncated,
    #[error("decode error")]
    DecodeError,
}

pub(super) const LZ78V_MAGIC: &[u8; 3] = b"LZV"; // variable-length variant
pub(super) const LZ78V_VERSION: u8 = 0x01;

// reuse Elias gamma (n>=1). We store index+1 (so that 0 index -> 1) to satisfy gamma domain, char 1B, stream ended after count pairs.
/// Header: MAGIC(3) VERSION(1) FLAGS(1) PAIRS(u32) PAYLOAD(bits...) PAD(1B)
pub fn lz78_encode_var_to_bytes(input: &str) -> Result<Vec<u8>, Lz78VarBitstreamError> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    for c in input.chars() {
        if (c as u32) > 0x7F {
            return Err(Lz78VarBitstreamError::NonAsciiInput);
        }
    }
    let symbols: Symbols = input.chars().collect();
    let code = Lz78Code::encode_internal(&symbols);
    // build bit payload
    let mut bits: Vec<u8> = Vec::new();
    for &(idx, ch) in &code {
        let val = (idx as u64) + 1; // gamma domain
        let gamma = crate::elias::elias_gamma_encode(val);
        bits.extend_from_slice(&gamma);
        let b = ch as u8;
        for i in (0..8).rev() {
            bits.push((b >> i) & 1);
        }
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
    // header
    let mut out = Vec::new();
    out.extend_from_slice(LZ78V_MAGIC);
    out.push(LZ78V_VERSION);
    out.push(0);
    out.extend_from_slice(&(code.len() as u32).to_be_bytes());
    out.extend_from_slice(&payload);
    out.push(pad as u8);
    Ok(out)
}

pub fn lz78_decode_var_from_bytes(data: &[u8]) -> Result<String, Lz78VarBitstreamError> {
    if data.is_empty() {
        return Ok(String::new());
    }
    if data.len() < 3 + 1 + 1 + 4 + 1 {
        return Err(Lz78VarBitstreamError::Truncated);
    }
    if &data[0..3] != LZ78V_MAGIC {
        return Err(Lz78VarBitstreamError::InvalidMagic);
    }
    if data[3] != LZ78V_VERSION {
        return Err(Lz78VarBitstreamError::UnsupportedVersion);
    }
    let _flags = data[4];
    let pairs = u32::from_be_bytes([data[5], data[6], data[7], data[8]]) as usize;
    if pairs == 0 {
        return Ok(String::new());
    }
    if data.len() < 9 + 1 {
        return Err(Lz78VarBitstreamError::Truncated);
    }
    let pad = *data.last().unwrap();
    if pad > 7 {
        return Err(Lz78VarBitstreamError::Truncated);
    }
    let payload = &data[9..data.len() - 1];
    let total_bits = payload.len() * 8 - (pad as usize);
    // bit iteration
    let mut idx_bit = 0usize;
    let mut internal: InternalCodeWords = Vec::with_capacity(pairs);
    for _ in 0..pairs {
        // gamma decode (index+1)
        // collect bits into temp vector forms
        // Implement inline gamma decode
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
            return Err(Lz78VarBitstreamError::Truncated);
        }
        let mut val: u64 = 0;
        for _ in 0..(zeros + 1) {
            if cur_pos >= total_bits {
                return Err(Lz78VarBitstreamError::Truncated);
            }
            let bit = (payload[cur_pos / 8] >> (7 - (cur_pos % 8))) & 1;
            cur_pos += 1;
            val = (val << 1) | bit as u64;
        }
        let index = (val - 1) as usize; // original index
                                        // next 8 bits char
        if cur_pos + 8 > total_bits {
            return Err(Lz78VarBitstreamError::Truncated);
        }
        let mut b = 0u8;
        for _ in 0..8 {
            let bit = (payload[cur_pos / 8] >> (7 - (cur_pos % 8))) & 1;
            cur_pos += 1;
            b = (b << 1) | bit;
        }
        internal.push((index, b as char));
        idx_bit = cur_pos;
    }
    Lz78Code::decode_internal_safe(&internal)
        .map(|syms| syms.into_iter().collect())
        .map_err(|_| Lz78VarBitstreamError::DecodeError)
}

// -------------- LZ78 + Huffman combo (char Huffman, index gamma) --------------
