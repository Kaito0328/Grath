use super::*;

pub(super) fn parse_csv(s: &str) -> Result<Vec<f64>> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|p| {
            p.trim()
                .parse::<f64>()
                .map_err(|e| StatisticsError::InvalidParameter {
                    what: "csv parse",
                    value: e.to_string(),
                })
        })
        .collect()
}

pub(super) fn parse_groups(s: &str) -> Result<Vec<Vec<f64>>> {
    // Groups are semicolon-separated; each group is comma-separated values.
    s.split(';').map(|g| parse_csv(g.trim())).collect()
}

pub(super) fn parse_vector(s: &str) -> Result<Vector<f64>> {
    let values = parse_csv(s)?;
    if values.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    Ok(Vector::new(values))
}

pub(super) fn parse_matrix(s: &str) -> Result<Matrix<f64>> {
    super::models::matrix(parse_matrix_rows(s)?)
}
pub(super) fn parse_matrix_rows(s: &str) -> Result<Vec<Vec<f64>>> {
    let rows: Vec<&str> = s
        .split(';')
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .collect();

    if rows.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }

    let mut cols = None;
    let mut data = Vec::new();
    for (row_idx, row) in rows.iter().enumerate() {
        let cells: Vec<&str> = row
            .split(',')
            .map(|cell| cell.trim())
            .filter(|cell| !cell.is_empty())
            .collect();

        if cells.is_empty() {
            return Err(StatisticsError::InvalidParameter {
                what: "matrix row",
                value: format!("row {} is empty", row_idx),
            });
        }

        match cols {
            None => cols = Some(cells.len()),
            Some(expected) if expected != cells.len() => {
                return Err(StatisticsError::InvalidParameter {
                    what: "matrix shape",
                    value: format!(
                        "row {} has {} cols, expected {}",
                        row_idx,
                        cells.len(),
                        expected
                    ),
                });
            }
            _ => {}
        }

        let mut parsed = Vec::with_capacity(cells.len());
        for (col_idx, cell) in cells.iter().enumerate() {
            let v = cell
                .parse::<f64>()
                .map_err(|e| StatisticsError::InvalidParameter {
                    what: "matrix parse",
                    value: format!("parse error at ({}, {}): {}", row_idx, col_idx, e),
                })?;
            parsed.push(v);
        }
        data.push(parsed);
    }

    Ok(data)
}

fn parse_u64_csv(s: &str) -> Result<Vec<u64>> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|p| {
            p.trim()
                .parse::<u64>()
                .map_err(|e| StatisticsError::InvalidParameter {
                    what: "u64 csv parse",
                    value: e.to_string(),
                })
        })
        .collect()
}

pub(super) fn parse_table(s: &str) -> Result<Vec<Vec<u64>>> {
    // Rows are separated by ';', columns by ','.
    s.split(';').map(|row| parse_u64_csv(row.trim())).collect()
}

pub(super) fn matrix_rows_as_vectors(m: &Matrix<f64>) -> Result<Vec<Vector<f64>>> {
    (0..m.rows)
        .map(|row| {
            m.row(row).map_err(|e| StatisticsError::InvalidParameter {
                what: "observations",
                value: e.to_string(),
            })
        })
        .collect()
}

pub(super) fn to_json<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|e| StatisticsError::InvalidParameter {
        what: "json serialize",
        value: e.to_string(),
    })
}

pub(super) fn parse_tail(s: &str) -> Tail {
    match s.to_lowercase().as_str() {
        "less" => Tail::Less,
        "greater" => Tail::Greater,
        _ => Tail::TwoSided,
    }
}
