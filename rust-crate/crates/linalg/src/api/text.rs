use crate::{LinalgError, Matrix, Vector};
pub(super) fn parse_matrix<T>(s: &str) -> std::result::Result<Matrix<T>, LinalgError>
where
    T: crate::Scalar + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    let s = s.trim();
    if s.is_empty() {
        return Err(LinalgError::InvalidArgument {
            text: "matrix string is empty".to_string(),
        });
    }

    let rows: Vec<&str> = s
        .split(';')
        .map(|r| r.trim())
        .filter(|r| !r.is_empty())
        .collect();
    if rows.is_empty() {
        return Err(LinalgError::InvalidArgument {
            text: "matrix has no rows".to_string(),
        });
    }

    let mut data: Vec<T> = Vec::new();
    let mut cols: Option<usize> = None;

    for (row_idx, row) in rows.iter().enumerate() {
        let cells: Vec<&str> = row
            .split(',')
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect();
        if cells.is_empty() {
            return Err(LinalgError::InvalidArgument {
                text: format!("row {} is empty", row_idx),
            });
        }

        match cols {
            None => cols = Some(cells.len()),
            Some(expected) if expected != cells.len() => {
                return Err(LinalgError::InvalidArgument {
                    text: format!(
                        "row {} has {} cols, expected {}",
                        row_idx,
                        cells.len(),
                        expected
                    ),
                });
            }
            _ => {}
        }

        for (col_idx, cell) in cells.iter().enumerate() {
            let v = cell
                .parse::<T>()
                .map_err(|e| LinalgError::InvalidArgument {
                    text: format!("parse error at ({}, {}): {}", row_idx, col_idx, e),
                })?;
            data.push(v);
        }
    }

    let cols = cols.unwrap_or(0);
    Matrix::new(rows.len(), cols, data)
}

pub(super) fn parse_vector<T>(s: &str) -> std::result::Result<Vector<T>, LinalgError>
where
    T: crate::Scalar + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    let s = s.trim();
    if s.is_empty() {
        return Err(LinalgError::InvalidArgument {
            text: "vector string is empty".to_string(),
        });
    }

    let values: std::result::Result<Vec<T>, LinalgError> = s
        .split([';', ','])
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .map(|cell| {
            cell.parse::<T>().map_err(|e| LinalgError::InvalidArgument {
                text: format!("vector parse error: {}", e),
            })
        })
        .collect();

    let values = values?;
    if values.is_empty() {
        return Err(LinalgError::InvalidArgument {
            text: "vector has no values".to_string(),
        });
    }

    Ok(Vector::new(values))
}

pub(super) fn format_matrix<T>(m: &Matrix<T>) -> String
where
    T: crate::Scalar + std::fmt::Display,
{
    let mut rows: Vec<String> = Vec::with_capacity(m.rows);
    for r in 0..m.rows {
        let mut cols: Vec<String> = Vec::with_capacity(m.cols);
        for c in 0..m.cols {
            cols.push(m[(r, c)].to_string());
        }
        rows.push(cols.join(","));
    }
    rows.join(";")
}

pub(super) fn format_vector<T>(v: &Vector<T>) -> String
where
    T: crate::Scalar + std::fmt::Display,
{
    v.data
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(";")
}
