use super::*;

pub(super) fn parse_gfp<const P: u16>(s: &str) -> Result<GFp<P>> {
    let s = s.trim();
    let v = s.parse::<i64>().map_err(|e| CodingError::InvalidArgument {
        text: format!("invalid integer '{s}': {e}"),
    })?;
    Ok(GFp::<P>::new(v))
}

pub(super) fn parse_bits_text(
    input: &str,
    expected_len: Option<usize>,
    name: &str,
) -> Result<Vec<GFp<2>>> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CodingError::InvalidArgument {
            text: format!("{name} must not be empty"),
        });
    }

    let raw_bits: Vec<u8> = if trimmed.contains(',') {
        trimmed
            .split(',')
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .map(parse_bit_token)
            .collect::<Result<Vec<_>>>()?
    } else {
        trimmed
            .chars()
            .map(|ch| parse_bit_char(ch, name))
            .collect::<Result<Vec<_>>>()?
    };

    parse_bit_bytes(&raw_bits, expected_len, name)
}

pub(super) fn parse_bit_bytes(
    bits: &[u8],
    expected_len: Option<usize>,
    name: &str,
) -> Result<Vec<GFp<2>>> {
    if let Some(expected) = expected_len {
        if bits.len() != expected {
            return Err(CodingError::InvalidParameters {
                text: format!("{name} length {} must equal {}", bits.len(), expected),
            });
        }
    }

    bits.iter()
        .copied()
        .map(|bit| match bit {
            0 => Ok(GFp::<2>(0)),
            1 => Ok(GFp::<2>(1)),
            _ => Err(CodingError::InvalidArgument {
                text: format!("{name} must contain only 0 or 1"),
            }),
        })
        .collect()
}

fn parse_bit_token(token: &str) -> Result<u8> {
    match token {
        "0" => Ok(0),
        "1" => Ok(1),
        _ => Err(CodingError::InvalidArgument {
            text: format!("invalid bit token '{token}'"),
        }),
    }
}

fn parse_bit_char(ch: char, name: &str) -> Result<u8> {
    match ch {
        '0' => Ok(0),
        '1' => Ok(1),
        _ => Err(CodingError::InvalidArgument {
            text: format!("{name} must contain only 0 or 1"),
        }),
    }
}

fn parse_binary_poly(bits: &[u8], name: &str) -> Result<Vec<GFp<2>>> {
    if bits.is_empty() {
        return Err(CodingError::InvalidArgument {
            text: format!("{name} must not be empty"),
        });
    }
    let poly = parse_bit_bytes(bits, None, name)?;
    if poly.first().is_some_and(|bit| bit.0 == 0) || poly.last().is_some_and(|bit| bit.0 == 0) {
        return Err(CodingError::InvalidArgument {
            text: format!("{name} must have constant term 1 and leading coefficient 1"),
        });
    }
    Ok(poly)
}

pub(super) fn build_reed_solomon(k: usize, n: usize, primitive_px: &[u8]) -> Result<ReedSolomon> {
    // Each API symbol is a byte, even for short codewords. Use GF(256)
    // with x^8 + x^4 + x^3 + x^2 + 1 (0x11D), low coefficient first.
    let bits = if primitive_px.is_empty() {
        &[1, 0, 1, 1, 1, 0, 0, 0, 1][..]
    } else {
        primitive_px
    };
    if bits.len() != 9 {
        return Err(CodingError::InvalidParameters {
            text: "byte symbols require a degree-8 modulus".into(),
        });
    }
    let field = FiniteField2m::new(&parse_binary_poly(bits, "primitive_px")?);
    if !primitive_px.is_empty() && (1..field.n).any(|i| field.alpha_pow(i) == 1) {
        return Err(CodingError::InvalidParameters {
            text: "primitive_px must generate all 255 nonzero symbols".into(),
        });
    }
    ReedSolomon::new_with_field(k, n, &field)
}

pub(super) fn build_binary_cyclic_code(n: usize, g_bits: &[u8]) -> Result<CyclicCode<GFp<2>>> {
    if n == 0 {
        return Err(CodingError::InvalidParameters {
            text: "n must be > 0".to_string(),
        });
    }
    let g = parse_binary_poly(g_bits, "g_bits")?;
    if g.len() > n + 1 {
        return Err(CodingError::InvalidParameters {
            text: format!("g_bits degree {} must be < n {}", g.len() - 1, n),
        });
    }
    Ok(CyclicCode::new(n, g))
}

pub(super) fn build_cyclic_generator_matrix(
    code: &CyclicCode<GFp<2>>,
) -> Result<GeneratorMatrix<GFp<2>>> {
    let k = code.k();
    let n = code.n;
    let mut matrix = Matrix::new(k, n, vec![GFp::<2>(0); k * n]).map_err(|e| {
        CodingError::InvalidParameters {
            text: format!("matrix new failed: {e}"),
        }
    })?;

    for row in 0..k {
        for (col_offset, coef) in code.g.iter().enumerate() {
            if *coef != GFp::<2>(0) {
                let col = (row + col_offset) % n;
                matrix[(row, col)] = matrix[(row, col)] + GFp::<2>(1);
            }
        }
    }

    Ok(GeneratorMatrix(matrix))
}

pub(super) fn parse_matrix_csv(input: &str) -> Result<Matrix<GFp<2>>> {
    let rows = input
        .split(|ch| ch == ';' || ch == '\n' || ch == '\r')
        .map(str::trim)
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>();

    if rows.is_empty() {
        return Err(CodingError::InvalidArgument {
            text: "matrix must not be empty".to_string(),
        });
    }

    let parsed_rows = rows
        .iter()
        .map(|row| {
            row.split(|ch: char| ch == ',' || ch.is_ascii_whitespace())
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(parse_bit_token)
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;

    let cols = parsed_rows[0].len();
    if cols == 0 {
        return Err(CodingError::InvalidArgument {
            text: "matrix must have at least one column".to_string(),
        });
    }
    if parsed_rows.iter().any(|row| row.len() != cols) {
        return Err(CodingError::InvalidArgument {
            text: "matrix rows must have the same number of columns".to_string(),
        });
    }

    let data = parsed_rows
        .into_iter()
        .flatten()
        .map(|bit| GFp::<2>(bit as u16))
        .collect::<Vec<_>>();
    Matrix::new(rows.len(), cols, data).map_err(|e| CodingError::InvalidArgument {
        text: format!("invalid matrix: {e}"),
    })
}

pub(super) fn matrix_to_csv(matrix: &Matrix<GFp<2>>) -> String {
    let mut rows = Vec::with_capacity(matrix.rows);
    for row in 0..matrix.rows {
        let entries = (0..matrix.cols)
            .map(|col| matrix[(row, col)].0.to_string())
            .collect::<Vec<_>>();
        rows.push(entries.join(","));
    }
    rows.join(";")
}

pub(super) fn gf2_vector_to_csv(bits: &[GFp<2>]) -> String {
    bits.iter()
        .map(|bit| bit.0.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn gf2_vector_to_bytes(bits: &[GFp<2>]) -> Vec<u8> {
    bits.iter().map(|bit| bit.0 as u8).collect()
}
