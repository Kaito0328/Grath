use super::*;
pub(super) fn is_vec_like_return(ret: &str) -> bool {
    let t = ret.trim().replace(' ', "");
    t.starts_with("Vec<") || t.starts_with("Result<Vec<")
}

pub(super) fn escape_ts_literal(s: &str) -> String {
    // 呼び出し側が引用符を付けるため、JSON 文字列の内側だけを返す。
    let quoted = serde_json::to_string(s).expect("serializing a string cannot fail");
    quoted[1..quoted.len() - 1].to_owned()
}

pub(super) fn is_json_string_expected(return_type: &str, expected: &str) -> bool {
    let ret = return_type.trim().replace(' ', "");
    let expected = expected.trim();
    let is_string_like = ret == "String"
        || ret.starts_with("Result<String>")
        || ret.starts_with("std::result::Result<String>");
    let is_json_like = (expected.starts_with('{') && expected.ends_with('}'))
        || (expected.starts_with('[') && expected.ends_with(']'));
    is_string_like && is_json_like && !expected.contains("\\\"")
}

pub(super) fn generate_api_input_expr(type_name: &str, input_val: &str) -> String {
    let mut t = type_name.trim();
    t = t.trim_start_matches('&').trim();
    if t.starts_with("mut") {
        t = t.trim_start_matches("mut").trim();
    }

    let t_no_space = t.replace(' ', "");
    if t_no_space.starts_with("Vec<") && t_no_space.ends_with('>') {
        let inner = &t_no_space[4..t_no_space.len() - 1];
        let parts: Vec<&str> = input_val
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        let arr = format!("[{}]", parts.join(", "));
        return match inner {
            "f64" => format!("new Float64Array({})", arr),
            "f32" => format!("new Float32Array({})", arr),
            "u8" => format!("new Uint8Array({})", arr),
            _ => "undefined".to_string(),
        };
    }

    match t_no_space.as_str() {
        "i64" | "u64" | "usize" | "isize" => input_val.to_string(),
        "i32" | "u32" | "f64" | "f32" => input_val.to_string(),
        "bool" => input_val.to_string(),
        "String" | "str" => format!("\"{}\"", escape_ts_literal(input_val)),
        _ => "undefined".to_string(),
    }
}

pub(super) fn parse_arg_type(arg_def: &str) -> (&str, bool) {
    if arg_def.contains("self") {
        return ("Self", true);
    }
    let parts: Vec<&str> = arg_def.split(':').collect();
    if parts.len() == 2 {
        (parts[1].trim(), false)
    } else {
        ("unknown", false)
    }
}

pub(super) fn generate_input_parser(
    type_name: &str,
    input_val: &str,
    namespace: &str,
    self_type: &str,
) -> String {
    let mut t = type_name.trim().trim_start_matches('&').trim();
    if t.starts_with("mut") {
        t = t.trim_start_matches("mut").trim();
    }
    let parse_self_func = format!("{}.{}ParseDto", namespace, self_type.to_case(Case::Camel));

    let t_no_space = t.replace(' ', "");
    if t_no_space.starts_with("Vec<") && t_no_space.ends_with('>') {
        let inner = &t_no_space[4..t_no_space.len() - 1];
        let parts: Vec<&str> = input_val
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        match inner {
            "i64" | "u64" | "usize" | "isize" => {
                let elems = parts
                    .iter()
                    .map(|s| format!("{}n", s))
                    .collect::<Vec<_>>()
                    .join(", ");
                return format!("[{}]", elems);
            }
            "i32" | "u32" | "f64" | "f32" => {
                return format!("[{}]", parts.join(", "));
            }
            "String" | "str" => {
                let elems = parts
                    .iter()
                    .map(|s| format!("\"{}\"", escape_ts_literal(s)))
                    .collect::<Vec<_>>()
                    .join(", ");
                return format!("[{}]", elems);
            }
            "Self" => {
                let elems = parts
                    .iter()
                    .map(|s| format!("{}(\"{}\")", parse_self_func, escape_ts_literal(s)))
                    .collect::<Vec<_>>()
                    .join(", ");
                return format!("[{}]", elems);
            }
            _ => {
                if matches!(inner.chars().next(), Some(c) if c.is_uppercase()) {
                    let parse_func =
                        format!("{}.{}ParseDto", namespace, inner.to_case(Case::Camel));
                    let elems = parts
                        .iter()
                        .map(|s| format!("{}(\"{}\")", parse_func, escape_ts_literal(s)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    return format!("[{}]", elems);
                }
                return "undefined".to_string();
            }
        }
    }

    match t {
        "i64" | "u64" | "usize" | "isize" => format!("{}n", input_val), // Can pass BigInt / decimal String here, wrapper accepts any
        "i32" | "u32" | "f64" | "f32" => input_val.to_string(),
        "bool" => input_val.to_string(),
        "String" | "str" => format!("\"{}\"", escape_ts_literal(input_val)),
        "Self" => format!("{}(\"{}\")", parse_self_func, escape_ts_literal(input_val)),
        _ => {
            if matches!(t.chars().next(), Some(c) if c.is_uppercase()) {
                format!(
                    "{}.{}ParseDto(\"{}\")",
                    namespace,
                    t.to_case(Case::Camel),
                    escape_ts_literal(input_val)
                )
            } else {
                "undefined".to_string()
            }
        }
    }
}

pub(super) fn is_object_type(type_name: &str, report: &ApiReport) -> bool {
    let t = type_name.trim();
    if t == "Self" || t.starts_with("Result") {
        return true;
    }
    if t == "String" || t == "bool" || t == "()" {
        return false;
    }
    report.structs.iter().any(|s| s.name == t)
}
