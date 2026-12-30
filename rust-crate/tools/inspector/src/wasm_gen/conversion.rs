use super::*;
pub(super) enum ArgConversion {
    None,
    InnerRef,
    InnerMove,
    InnerClone,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum ErrConversion {
    ToAppError,
    DebugString,
}

pub(super) enum RetConversion {
    None,
    Wrap(String),
    ResultWrap(String, ErrConversion),
    ResultSimple(ErrConversion),
    VecToCsv,
}

pub(super) fn convert_arg_type(
    raw_type: &str,
    self_wrapper: &str,
    valid_structs: &HashSet<String>,
) -> (String, ArgConversion) {
    let t = raw_type.trim();
    // syn token streams often emit borrowed strings as "& str" (with a space).
    // Normalize common cases so we don't incorrectly treat them as unsupported.
    let t_no_space = t.replace(' ', "");

    match t_no_space.as_str() {
        "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize" | "isize" => {
            return (t_no_space.to_string(), ArgConversion::None);
        }
        "String" => return ("String".to_string(), ArgConversion::None),
        "&str" => return ("&str".to_string(), ArgConversion::None),
        "Self" => return (self_wrapper.to_string(), ArgConversion::InnerMove),
        _ => {}
    }

    if t_no_space.starts_with('&') {
        // Use the original string to preserve things like "& mut T", but normalize spaces.
        let inner = t.trim_start_matches('&').trim();
        let inner_no_space = inner.replace(' ', "");
        if inner == "Self" {
            return (format!("&{}", self_wrapper), ArgConversion::InnerRef);
        }
        if inner_no_space == "str" {
            return ("&str".to_string(), ArgConversion::None);
        }
        if valid_structs.contains(&inner_no_space) {
            return (format!("&Wasm{}", inner_no_space), ArgConversion::InnerRef);
        }
        return (String::new(), ArgConversion::None);
    }
    if valid_structs.contains(&t_no_space) {
        // ★変更: 安全のため常に Clone して渡す
        // (パフォーマンスは落ちるが、null pointer エラーは防げる)
        return (format!("Wasm{}", t_no_space), ArgConversion::InnerClone);
    }
    (String::new(), ArgConversion::None)
}

pub(super) fn convert_return_type(
    raw_type: &str,
    self_wrapper: &str,
    valid_structs: &HashSet<String>,
) -> (String, RetConversion) {
    let t = raw_type.trim();

    let t_no_space = t.replace(' ', "");
    if t_no_space.starts_with("Vec<") && t_no_space.ends_with('>') {
        let inner = &t_no_space[4..t_no_space.len() - 1];

        // Prefer typed arrays for primitive numeric vectors.
        if inner == "f64" || inner == "f32" || inner == "u8" {
            return (format!("Vec<{}>", inner), RetConversion::None);
        }

        // Only support Vec<T> where T can be stringified.
        // For custom types in this repo, Display is expected; primitives also work.
        if inner == "Self" || valid_structs.contains(inner) {
            return ("String".to_string(), RetConversion::VecToCsv);
        }
        match inner {
            "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize" | "isize"
            | "String" | "str" => return ("String".to_string(), RetConversion::VecToCsv),
            _ => {
                return (String::new(), RetConversion::None);
            }
        }
    }

    if t == "()" {
        return ("()".to_string(), RetConversion::None);
    }
    match t {
        "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "String" => {
            return (t.to_string(), RetConversion::None);
        }
        "Self" => {
            return (
                self_wrapper.to_string(),
                RetConversion::Wrap(self_wrapper.to_string()),
            );
        }
        _ => {}
    }

    // Result-like return types (fully-qualified or aliased).
    // NOTE: Do NOT try to take the last path segment of the whole type string,
    // because generic arguments can contain `::` paths (e.g. `Result<T, foo::BarError>`).
    if t_no_space.starts_with("Result<") || t_no_space.contains("::Result<") {
        if let Some((ok_ty_raw, err_ty_raw)) = extract_result_ok_err(t) {
            let inner = ok_ty_raw;
            let err_norm = normalize_type_ident(&err_ty_raw);
            let err_path = err_ty_raw.trim().replace(' ', "");
            let is_external_std = err_path.starts_with("std::")
                || err_path.starts_with("core::")
                || err_path.starts_with("alloc::");
            let is_known_internal = !err_path.contains("::")
                || err_path.starts_with("crate::")
                || err_path.starts_with("algebraic::")
                || err_path.starts_with("common::");
            let err_conv = if err_norm.ends_with("Error") && !is_external_std && is_known_internal {
                ErrConversion::ToAppError
            } else {
                ErrConversion::DebugString
            };

            // Result<Vec<T>, E>
            let inner_no_space = inner.replace(' ', "");
            if inner_no_space.starts_with("Vec<") && inner_no_space.ends_with('>') {
                let v_inner = &inner_no_space[4..inner_no_space.len() - 1];
                // Prefer typed arrays for common primitives.
                if v_inner == "f64" || v_inner == "f32" || v_inner == "u8" {
                    return (
                        format!("std::result::Result<Vec<{}>, JsError>", v_inner),
                        RetConversion::ResultSimple(err_conv),
                    );
                }
                // Fallback: CSV string for other Vec<T>.
                match v_inner {
                    "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize" | "isize"
                    | "String" | "str" => {
                        return (
                            "std::result::Result<String, JsError>".to_string(),
                            RetConversion::ResultWrap("vec_to_csv".to_string(), err_conv),
                        );
                    }
                    _ => {
                        if v_inner == "Self" || valid_structs.contains(v_inner) {
                            return (
                                "std::result::Result<String, JsError>".to_string(),
                                RetConversion::ResultWrap("vec_to_csv".to_string(), err_conv),
                            );
                        }
                    }
                }
                return (String::new(), RetConversion::None);
            }

            if inner == "Self" {
                return (
                    format!("std::result::Result<{}, JsError>", self_wrapper),
                    RetConversion::ResultWrap(self_wrapper.to_string(), err_conv),
                );
            }
            if inner == "()" {
                return (
                    "std::result::Result<(), JsError>".to_string(),
                    RetConversion::ResultSimple(err_conv),
                );
            }
            match inner.as_str() {
                "String" | "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize"
                | "isize" => {
                    return (
                        format!("std::result::Result<{}, JsError>", inner),
                        RetConversion::ResultSimple(err_conv),
                    )
                }
                _ => {
                    if valid_structs.contains(&inner) {
                        let wrapper = format!("Wasm{}", inner);
                        return (
                            format!("std::result::Result<{}, JsError>", wrapper),
                            RetConversion::ResultWrap(wrapper, err_conv),
                        );
                    }
                    return (String::new(), RetConversion::None);
                }
            }
        }

        // Support `Result<T>` aliases (error type is implicit/unknown here).
        if let Some(ok_ty_raw) = extract_generic_inner(t, "Result") {
            let inner = ok_ty_raw;
            let err_conv = ErrConversion::DebugString;

            let inner_no_space = inner.replace(' ', "");
            if inner_no_space.starts_with("Vec<") && inner_no_space.ends_with('>') {
                let v_inner = &inner_no_space[4..inner_no_space.len() - 1];
                if v_inner == "f64" || v_inner == "f32" || v_inner == "u8" {
                    return (
                        format!("std::result::Result<Vec<{}>, JsError>", v_inner),
                        RetConversion::ResultSimple(err_conv),
                    );
                }
                match v_inner {
                    "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize" | "isize"
                    | "String" | "str" => {
                        return (
                            "std::result::Result<String, JsError>".to_string(),
                            RetConversion::ResultWrap("vec_to_csv".to_string(), err_conv),
                        );
                    }
                    _ => {
                        if v_inner == "Self" || valid_structs.contains(v_inner) {
                            return (
                                "std::result::Result<String, JsError>".to_string(),
                                RetConversion::ResultWrap("vec_to_csv".to_string(), err_conv),
                            );
                        }
                    }
                }
                return (String::new(), RetConversion::None);
            }

            if inner == "Self" {
                return (
                    format!("std::result::Result<{}, JsError>", self_wrapper),
                    RetConversion::ResultWrap(self_wrapper.to_string(), err_conv),
                );
            }
            if inner == "()" {
                return (
                    "std::result::Result<(), JsError>".to_string(),
                    RetConversion::ResultSimple(err_conv),
                );
            }
            match inner.as_str() {
                "String" | "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize"
                | "isize" => {
                    return (
                        format!("std::result::Result<{}, JsError>", inner),
                        RetConversion::ResultSimple(err_conv),
                    )
                }
                _ => {
                    let inner_norm = normalize_type_ident(&inner);
                    if valid_structs.contains(&inner_norm) {
                        let wrapper = format!("Wasm{}", inner_norm);
                        return (
                            format!("std::result::Result<{}, JsError>", wrapper),
                            RetConversion::ResultWrap(wrapper, err_conv),
                        );
                    }
                    return (String::new(), RetConversion::None);
                }
            }
        }

        return (
            "std::result::Result<JsValue, JsError>".to_string(),
            RetConversion::ResultSimple(ErrConversion::DebugString),
        );
    }

    if valid_structs.contains(t) {
        let wrapper = format!("Wasm{}", t);
        return (wrapper.clone(), RetConversion::Wrap(wrapper));
    }

    (String::new(), RetConversion::None)
}
