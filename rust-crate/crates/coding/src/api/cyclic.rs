use super::*;

impl CodingApi {
    pub fn bch_new_auto_json(m: usize, t: usize) -> Result<String> {
        let code = BCHCode::new_auto(m, t);
        Ok(format!(
            r#"{{"n":{},"k":{},"t":{}}}"#,
            code.n,
            code.k(),
            code.t
        ))
    }

    pub fn bch_encode_auto(m: usize, t: usize, msg_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = BCHCode::new_auto(m, t);
        let msg = Message::from(Vector::from(parse_bit_bytes(
            &msg_bits,
            Some(code.k()),
            "msg_bits",
        )?));
        let encoded = code.encode(&msg)?;
        Ok(gf2_vector_to_bytes(encoded.as_ref().as_ref()))
    }

    pub fn bch_decode_bm(m: usize, t: usize, recv_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = BCHCode::new_auto(m, t);
        let recv = Codeword::from(Vector::from(parse_bit_bytes(
            &recv_bits,
            Some(code.n),
            "recv_bits",
        )?));
        let corrected = code.decode_bm(&recv, 1)?;
        Ok(gf2_vector_to_bytes(corrected.as_ref().as_ref()))
    }

    pub fn bch_new_json(n: usize, g_bits: Vec<u8>) -> Result<String> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let k = code.k();
        let t = (n.saturating_sub(k)) / 2;
        Ok(format!(r#"{{"n":{},"k":{},"t":{}}}"#, n, k, t))
    }

    pub fn bch_encode(n: usize, g_bits: Vec<u8>, msg_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let msg = Message::from(Vector::from(parse_bit_bytes(
            &msg_bits,
            Some(code.k()),
            "msg_bits",
        )?));
        let encoded = code.encode(&msg)?;
        Ok(gf2_vector_to_bytes(encoded.as_ref().as_ref()))
    }

    pub fn bch_decode_bm_with_g(n: usize, g_bits: Vec<u8>, recv_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let recv = Codeword::from(Vector::from(parse_bit_bytes(
            &recv_bits,
            Some(n),
            "recv_bits",
        )?));
        let corrected = code.decode_lut(&recv)?;
        Ok(gf2_vector_to_bytes(corrected.as_ref().as_ref()))
    }

    pub fn cyclic_new_json(n: usize, g_bits: Vec<u8>) -> Result<String> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        Ok(format!(r#"{{"n":{},"k":{}}}"#, n, code.k()))
    }

    pub fn cyclic_encode(n: usize, g_bits: Vec<u8>, msg_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let msg = Message::from(Vector::from(parse_bit_bytes(
            &msg_bits,
            Some(code.k()),
            "msg_bits",
        )?));
        let encoded = code.encode(&msg)?;
        Ok(gf2_vector_to_bytes(encoded.as_ref().as_ref()))
    }

    pub fn cyclic_decode_lut(n: usize, g_bits: Vec<u8>, recv_bits: Vec<u8>) -> Result<Vec<u8>> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let recv = Codeword::from(Vector::from(parse_bit_bytes(
            &recv_bits,
            Some(n),
            "recv_bits",
        )?));
        let corrected = code.decode_lut(&recv)?;
        Ok(gf2_vector_to_bytes(corrected.as_ref().as_ref()))
    }

    pub fn gf2_cyclic_generator_matrix(n: usize, g_bits: Vec<u8>) -> Result<String> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let generator = build_cyclic_generator_matrix(&code)?;
        Ok(matrix_to_csv(&generator.0))
    }

    pub fn gf2_cyclic_parity_check_matrix(n: usize, g_bits: Vec<u8>) -> Result<String> {
        let code = build_binary_cyclic_code(n, &g_bits)?;
        let generator = build_cyclic_generator_matrix(&code)?;
        let parity = parity_check_from_generator(&generator)?;
        Ok(matrix_to_csv(&parity.0))
    }

    pub fn gf2_parity_check_from_generator_matrix(g_csv: String) -> Result<String> {
        let generator = GeneratorMatrix(parse_matrix_csv(&g_csv)?);
        let parity = parity_check_from_generator(&generator)?;
        Ok(matrix_to_csv(&parity.0))
    }

    pub fn gf2_syndrome(h_csv: String, r_bits: String) -> Result<String> {
        let parity = crate::ParityCheckMatrix(parse_matrix_csv(&h_csv)?);
        let recv = Codeword::from(Vector::from(parse_bits_text(
            &r_bits,
            Some(parity.0.cols),
            "r_bits",
        )?));
        let syndrome = compute_syndrome_gf2(&parity, &recv);
        Ok(gf2_vector_to_csv(syndrome.as_ref().as_ref()))
    }
}
