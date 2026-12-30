use crate::code_utils::{compute_syndrome_gf2, parity_check_from_generator};
use crate::error::{CodingError, Result};
use crate::{
    BCHCode, Codeword, CyclicCode, GeneratorMatrix, Hamming74, LinearCode, Message, ReedSolomon,
};

use common::prelude::{GrathCrateApi, GrathDto, GrathTypeApi};
use finite_field::field2m::FiniteField2m;
use finite_field::gfext::GFExt;
use finite_field::gfp::GFp;
use linalg::{Matrix, Vector};
use std::collections::BTreeMap;

pub struct CodingApi;

/// Regression fixture for the generated DTO boundary.  It is deliberately
/// small and uses only serde-native fields so the inspector can prove the
/// Rust → WASM → TypeScript path without a handwritten wasm DTO module.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DtoPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind")]
pub enum DtoLabel {
    Origin,
    Named { name: String },
}

impl GrathDto for DtoPoint {}
impl GrathDto for DtoLabel {}

pub struct DtoFixtureApi;

impl GrathCrateApi for CodingApi {
    const CRATE_NAME: &'static str = "coding";
}

impl GrathTypeApi for DtoFixtureApi {
    type Target = DtoPoint;
    const TS_NAME: &'static str = "DtoPoint";
}

impl DtoFixtureApi {
    pub fn new(x: f64, y: f64) -> DtoPoint {
        DtoPoint { x, y }
    }

    pub fn translate(point: DtoPoint, dx: f64, dy: f64) -> DtoPoint {
        DtoPoint {
            x: point.x + dx,
            y: point.y + dy,
        }
    }

    pub fn batch(points: Vec<DtoPoint>) -> Vec<DtoPoint> {
        points
    }

    pub fn maybe(point: Option<DtoPoint>) -> Option<DtoPoint> {
        point
    }

    pub fn pair(value: (DtoPoint, i32)) -> (DtoPoint, i32) {
        value
    }

    pub fn fixed(values: [DtoPoint; 2]) -> [DtoPoint; 2] {
        values
    }

    pub fn by_name(values: BTreeMap<String, DtoPoint>) -> BTreeMap<String, DtoPoint> {
        values
    }

    pub fn label(value: DtoLabel) -> DtoLabel {
        value
    }

    pub fn nested(point: Option<DtoPoint>) -> Result<Option<Vec<DtoPoint>>> {
        Ok(point.map(|value| vec![value]))
    }

    pub fn checked(point: DtoPoint) -> Result<DtoPoint> {
        if point.x.is_finite() && point.y.is_finite() && point.x >= 0.0 && point.y >= 0.0 {
            Ok(point)
        } else {
            Err(CodingError::InvalidParameters {
                text: "point coordinates must be finite and non-negative".to_string(),
            })
        }
    }

    /// Kept unsupported on purpose: specs must expose this unregistered boundary
    /// with a remediation instead of silently omitting the API.
    pub fn unsupported_range(_range: std::ops::Range<i32>) -> DtoPoint {
        Self::new(0.0, 0.0)
    }
}

impl CodingApi {
    pub fn hamming74_encode(bits4: String) -> Result<String> {
        let parsed = parse_bits_text(&bits4, Some(4), "bits4")?;
        let msg = Message::<GFp<2>>(Vector::from(parsed));
        let code = Hamming74::default();
        let cw = code.encode(&msg)?;
        Ok(gf2_vector_to_csv(cw.as_ref().as_ref()))
    }

    pub fn hamming74_encode_len(bits4: String) -> Result<usize> {
        let bits4 = bits4.trim();
        if bits4.is_empty() {
            return Err(CodingError::InvalidArgument {
                text: "expected 4 bits (e.g. '1010' or '1,0,1,0')".to_string(),
            });
        }

        let bits_str = if bits4.contains(',') { bits4 } else { bits4 };

        let parsed: Vec<GFp<2>> = if bits_str.contains(',') {
            let parts: Vec<&str> = bits_str
                .split(',')
                .map(|x| x.trim())
                .filter(|x| !x.is_empty())
                .collect();
            if parts.len() != 4 {
                return Err(CodingError::InvalidArgument {
                    text: "expected 4 comma-separated bits (e.g. '1,0,1,0')".to_string(),
                });
            }
            parts
                .into_iter()
                .map(|p| match p {
                    "0" => Ok(GFp::<2>(0)),
                    "1" => Ok(GFp::<2>(1)),
                    _ => Err(CodingError::InvalidArgument {
                        text: "bits must be only 0 or 1".to_string(),
                    }),
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            if bits_str.chars().count() != 4 {
                return Err(CodingError::InvalidArgument {
                    text: "expected 4 bits (e.g. '1010')".to_string(),
                });
            }

            let mut bits: Vec<GFp<2>> = Vec::with_capacity(4);
            for c in bits_str.chars() {
                match c {
                    '0' => bits.push(GFp::<2>(0)),
                    '1' => bits.push(GFp::<2>(1)),
                    _ => {
                        return Err(CodingError::InvalidArgument {
                            text: "bits must be only '0' or '1'".to_string(),
                        });
                    }
                }
            }
            bits
        };

        if parsed.len() != 4 {
            return Err(CodingError::InvalidArgument {
                text: "expected 4 bits".to_string(),
            });
        }

        let msg = Message::<GFp<2>>(Vector::from(parsed));
        let code = Hamming74::default();
        let cw = code.encode(&msg)?;
        Ok(cw.len())
    }

    /// A tiny reference example over GF(5):
    /// - Generator matrix (k=2, n=3):
    ///   [1 0 2]
    ///   [0 1 3]
    /// - Input message: "u0,u1" (two integers, mod 5)
    /// - Returns the 3rd symbol (index 2) of the resulting codeword (as decimal string).
    pub fn linear_code_gf5_third(u0: String, u1: String) -> Result<String> {
        let msg = Vector::from(vec![parse_gfp::<5>(&u0)?, parse_gfp::<5>(&u1)?]);

        let g: Matrix<GFp<5>> = Matrix::new(
            2,
            3,
            vec![
                GFp::<5>(1),
                GFp::<5>(0),
                GFp::<5>(2),
                GFp::<5>(0),
                GFp::<5>(1),
                GFp::<5>(3),
            ],
        )?;

        let code = LinearCode::<GFp<5>>::new(g);
        let cw = code.encode(&Message::<GFp<5>>(msg))?;
        Ok(cw[2].0.to_string())
    }

    pub fn reed_solomon_encode(
        k: usize,
        n: usize,
        msg: Vec<u8>,
        primitive_px: Vec<u8>,
    ) -> Result<Vec<u8>> {
        let rs = build_reed_solomon(k, n, &primitive_px)?;
        if msg.len() != k {
            return Err(CodingError::InvalidParameters {
                text: format!("message length {} must equal k {}", msg.len(), k),
            });
        }
        let payload = msg
            .into_iter()
            .map(|byte| GFExt::<GFp<2>>::from_u8(rs.field.px_arc(), byte))
            .collect::<Vec<_>>();
        let codeword = rs.encode(&Message::from(Vector::from(payload)))?;
        Ok(codeword
            .as_ref()
            .as_ref()
            .iter()
            .map(GFExt::<GFp<2>>::to_u8)
            .collect())
    }

    pub fn reed_solomon_decode_bm(
        k: usize,
        n: usize,
        recv: Vec<u8>,
        primitive_px: Vec<u8>,
    ) -> Result<Vec<u8>> {
        let rs = build_reed_solomon(k, n, &primitive_px)?;
        if recv.len() != n {
            return Err(CodingError::InvalidParameters {
                text: format!("received length {} must equal n {}", recv.len(), n),
            });
        }
        let received = recv
            .into_iter()
            .map(|byte| GFExt::<GFp<2>>::from_u8(rs.field.px_arc(), byte))
            .collect::<Vec<_>>();
        let decoded = rs.decode_bm(&Codeword::from(Vector::from(received)))?;
        Ok(decoded
            .decoded
            .as_ref()
            .as_ref()
            .iter()
            .map(GFExt::<GFp<2>>::to_u8)
            .collect())
    }
}

mod parsing;
use parsing::*;
mod cyclic;
