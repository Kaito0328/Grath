pub(super) fn normalize_type_ident(type_str: &str) -> String {
    let t = type_str.trim().replace(' ', "");
    let t = t.trim_start_matches('&').trim_start_matches("mut");
    t.rsplit("::").next().unwrap_or("").to_string()
}

pub(super) fn extract_result_ok_err(type_str: &str) -> Option<(String, String)> {
    let start_key = "Result<";
    let start_key_space = "Result <";
    let start = if let Some(idx) = type_str.find(start_key) {
        idx + start_key.len()
    } else if let Some(idx) = type_str.find(start_key_space) {
        idx + start_key_space.len()
    } else {
        return None;
    };

    let rest = &type_str[start..];
    let mut depth: i32 = 0;
    let mut split_at: Option<usize> = None;
    let mut end_at: Option<usize> = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                if depth == 0 {
                    end_at = Some(i);
                    break;
                }
                depth -= 1;
            }
            ',' if depth == 0 && split_at.is_none() => split_at = Some(i),
            _ => {}
        }
    }

    let split_at = split_at?;
    let end_at = end_at.or_else(|| rest.rfind('>'))?;

    let ok = rest[..split_at].trim().to_string();
    let err = rest[split_at + 1..end_at].trim().to_string();
    Some((ok, err))
}

pub(super) fn extract_generic_inner(type_str: &str, outer: &str) -> Option<String> {
    let start_key = format!("{}<", outer);
    let start_key_space = format!("{} <", outer);

    let start = if let Some(idx) = type_str.find(&start_key) {
        idx + start_key.len()
    } else if let Some(idx) = type_str.find(&start_key_space) {
        idx + start_key_space.len()
    } else {
        return None;
    };

    let rest = &type_str[start..];
    let end = rest.find(',').or_else(|| rest.rfind('>'))?;

    Some(rest[0..end].trim().to_string())
}
