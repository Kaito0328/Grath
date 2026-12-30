use super::*;

#[derive(Debug, Error)]
pub enum JonesBitstreamError {
    #[error("non-ascii input")]
    NonAsciiInput,
    #[error("empty input")]
    EmptyInput,
    #[error("invalid magic")]
    InvalidMagic,
    #[error("unsupported version")]
    UnsupportedVersion,
    #[error("truncated stream")]
    Truncated,
    #[error("decode error")]
    DecodeError,
    #[error("range error")]
    RangeError,
}

pub(super) const JON_MAGIC: &[u8; 3] = b"JON";
pub(super) const JON_VERSION: u8 = 0x01;

/// ASCII 文字列を Jones 高精度整数区間符号 (64bit コード) 自己完結化。
/// Format:
/// MAGIC(3) VERSION(1) FLAGS(1) ORIG_LEN(u32) S(u8)
///   symbols[S]
///   counts[S] (u32 BE)
///   TOTAL(u64) (sum counts)
///   CODE_BITS(u16) (= 64 固定)
///   PAYLOAD (8 bytes = 64 bits)
///   PAD(u8) 常に 0 (将来拡張余地)
fn build_cum_from_counts(
    alphabet: &[Symbol],
    counts: &[u64],
) -> (HashMap<Symbol, (u64, u64)>, u64) {
    let mut cum = HashMap::new();
    let mut acc = 0u64;
    for (i, &s) in alphabet.iter().enumerate() {
        let c = counts[i].max(1);
        let l = acc;
        let r = l + c;
        cum.insert(s, (l, r));
        acc = r;
    }
    (cum, acc)
}
pub fn encode_jones_to_bytes(input: &str) -> Result<Vec<u8>, JonesBitstreamError> {
    if input.is_empty() {
        return Err(JonesBitstreamError::EmptyInput);
    }
    let mut freq: HashMap<Symbol, u64> = HashMap::new();
    for c in input.chars() {
        if (c as u32) > 0x7F {
            return Err(JonesBitstreamError::NonAsciiInput);
        }
        *freq.entry(c).or_insert(0) += 1;
    }
    let mut alphabet: Alphabet = freq.keys().copied().collect();
    alphabet.sort();
    let counts_u64: Vec<u64> = alphabet.iter().map(|s| freq[s]).collect();
    let (cum, total) = build_cum_from_counts(&alphabet, &counts_u64);
    if total == 0 {
        return Err(JonesBitstreamError::EmptyInput);
    }
    let jc = JonesCode {
        alphabet: alphabet.clone(),
        cum: cum.clone(),
        total,
    };
    let symbols: Symbols = input.chars().collect();
    let bits = jc.encode(&symbols); // 64 bits
    let k: u16 = bits.len() as u16; // should be 64
                                    // pack exactly 64 bits into 8 bytes
    let mut payload = Vec::with_capacity(8);
    let mut cur = 0u8;
    let mut filled = 0u8;
    for &b in &bits {
        cur = (cur << 1) | (b & 1);
        filled += 1;
        if filled == 8 {
            payload.push(cur);
            cur = 0;
            filled = 0;
        }
    }
    let pad: u8 = 0; // always aligned (64)
    let mut out = Vec::new();
    out.extend_from_slice(JON_MAGIC);
    out.push(JON_VERSION);
    out.push(0); // flags
    out.extend_from_slice(&(symbols.len() as u32).to_be_bytes()); // original length
    out.push(alphabet.len() as u8); // S
    for &s in &alphabet {
        out.push(s as u8);
    } // symbols
    for c in &counts_u64 {
        out.extend_from_slice(&(*c as u32).to_be_bytes());
    } // counts
    out.extend_from_slice(&total.to_be_bytes()); // TOTAL u64
    out.extend_from_slice(&k.to_be_bytes()); // K u16
    out.extend_from_slice(&payload);
    out.push(pad); // pad=0
    Ok(out)
}

pub fn decode_jones_from_bytes(data: &[u8]) -> Result<String, JonesBitstreamError> {
    if data.len() < 3 + 1 + 1 + 4 + 1 {
        return Err(JonesBitstreamError::Truncated);
    }
    if &data[0..3] != JON_MAGIC {
        return Err(JonesBitstreamError::InvalidMagic);
    }
    if data[3] != JON_VERSION {
        return Err(JonesBitstreamError::UnsupportedVersion);
    }
    let _flags = data[4];
    let orig_len = u32::from_be_bytes([data[5], data[6], data[7], data[8]]) as usize;
    let s_count = data[9] as usize;
    let mut offset = 10;
    if data.len() < offset + s_count {
        return Err(JonesBitstreamError::Truncated);
    }
    let symbols_bytes = &data[offset..offset + s_count];
    offset += s_count;
    let counts_bytes = 4 * s_count;
    if data.len() < offset + counts_bytes + 8 + 2 + 1 {
        return Err(JonesBitstreamError::Truncated);
    }
    let mut counts: Vec<u64> = Vec::with_capacity(s_count);
    for i in 0..s_count {
        let c = u32::from_be_bytes([
            data[offset + 4 * i],
            data[offset + 4 * i + 1],
            data[offset + 4 * i + 2],
            data[offset + 4 * i + 3],
        ]) as u64;
        counts.push(c);
    }
    offset += counts_bytes;
    let total = u64::from_be_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
        data[offset + 4],
        data[offset + 5],
        data[offset + 6],
        data[offset + 7],
    ]);
    offset += 8;
    let k = u16::from_be_bytes([data[offset], data[offset + 1]]) as usize;
    offset += 2;
    if k == 0 {
        return Err(JonesBitstreamError::RangeError);
    }
    if data.len() < offset + 1 {
        return Err(JonesBitstreamError::Truncated);
    }
    let pad = *data.last().ok_or(JonesBitstreamError::Truncated)?;
    if pad > 7 {
        return Err(JonesBitstreamError::DecodeError);
    }
    if offset > data.len() - 1 {
        return Err(JonesBitstreamError::Truncated);
    }
    let payload = &data[offset..data.len() - 1];
    let total_bits = payload.len() * 8 - (pad as usize);
    if total_bits != k {
        return Err(JonesBitstreamError::DecodeError);
    }
    let mut bits: CodeWords = Vec::with_capacity(k);
    for i in 0..k {
        let byte = payload[i / 8];
        let bit = (byte >> (7 - (i % 8))) & 1;
        bits.push(bit);
    }
    let alphabet: Alphabet = symbols_bytes.iter().map(|&b| b as char).collect();
    let (cum, total_check) = build_cum_from_counts(&alphabet, &counts);
    if total_check != total {
        return Err(JonesBitstreamError::RangeError);
    }
    let jc = JonesCode {
        alphabet: alphabet.clone(),
        cum,
        total,
    };
    let decoded_syms = jc.decode(orig_len, &bits);
    if decoded_syms.len() != orig_len {
        return Err(JonesBitstreamError::DecodeError);
    }
    Ok(decoded_syms.into_iter().collect())
}
