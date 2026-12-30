use super::{dto_ts_name, BoundaryMode, RustPrimitive, RustType};

pub(super) fn rust_type_to_ts_wasm(ty: &str) -> Option<String> {
    let mut t = ty.trim().replace(' ', "");
    if t.starts_with("&mut") {
        t = t[4..].to_string();
    } else if t.starts_with('&') {
        t = t[1..].to_string();
    }

    // Result-like return types.
    // Support both fully-qualified and aliased forms, and both `Result<T, E>` and `Result<T>`.
    if let Some(inner) = t
        .strip_prefix("Result<")
        .or_else(|| t.strip_prefix("std::result::Result<"))
        .or_else(|| t.strip_prefix("core::result::Result<"))
        .or_else(|| t.strip_prefix("anyhow::Result<"))
    {
        if t.ends_with('>') {
            let inner = &inner[..inner.len() - 1];
            let ok = inner.split_once(',').map(|(ok, _)| ok).unwrap_or(inner);
            return rust_type_to_ts_wasm(ok);
        }
    }

    if let Some(inner) = t
        .strip_prefix("Vec<")
        .or_else(|| t.strip_prefix("std::vec::Vec<"))
        .or_else(|| t.strip_prefix("alloc::vec::Vec<"))
    {
        if !t.ends_with('>') {
            return None;
        }
        let inner = &inner[..inner.len() - 1];
        return match inner {
            "f64" => Some("Float64Array".to_string()),
            "f32" => Some("Float32Array".to_string()),
            "u8" => Some("Uint8Array".to_string()),
            _ => None,
        };
    }

    // Handle fully-qualified primitives like `std::string::String` by looking at the last segment.
    let last = t.rsplit("::").next().unwrap_or(&t);

    match last {
        "()" => Some("void".to_string()),
        "bool" => Some("boolean".to_string()),
        "String" | "str" | "char" => Some("string".to_string()),
        "f64" | "f32" | "i32" | "u32" | "i16" | "u16" | "i8" | "u8" | "usize" | "isize" => {
            Some("number".to_string())
        }
        // In this SDK we prefer ergonomic number APIs for JS consumers.
        // Large integers may lose precision, but this keeps wrapper generation complete.
        "i64" | "u64" => Some("number".to_string()),
        _ => None,
    }
}

pub(super) fn is_i64_u64_like(ty: &str) -> bool {
    let mut t = ty.trim().replace(' ', "");
    if t.starts_with("&mut") {
        t = t[4..].to_string();
    } else if t.starts_with('&') {
        t = t[1..].to_string();
    }

    if let Some(inner) = t
        .strip_prefix("Result<")
        .or_else(|| t.strip_prefix("std::result::Result<"))
        .or_else(|| t.strip_prefix("core::result::Result<"))
        .or_else(|| t.strip_prefix("anyhow::Result<"))
    {
        if t.ends_with('>') {
            let inner = &inner[..inner.len() - 1];
            let ok = inner.split_once(',').map(|(ok, _)| ok).unwrap_or(inner);
            return is_i64_u64_like(ok);
        }
    }

    if let Some(inner) = t.strip_prefix("Option<") {
        if t.ends_with('>') {
            let inner = &inner[..inner.len() - 1];
            return is_i64_u64_like(inner);
        }
    }

    let last = t.rsplit("::").next().unwrap_or(&t);
    matches!(last, "i64" | "u64")
}

pub(super) fn type_api_public_ts_type(
    ty: &RustType,
    codec: &crate::codec::BoundaryCodec,
    input: bool,
) -> String {
    if !matches!(codec.mode, BoundaryMode::Dto) {
        return if input {
            codec.ts_input_type.clone()
        } else {
            codec.ts_output_type.clone()
        };
    }
    dto_ts_type(ty)
}

/// The registry owns the decision to use DTO transport. This renderer only
/// turns an already-approved DTO Rust shape into the public TS spelling.
pub(super) fn dto_ts_type(ty: &RustType) -> String {
    match ty.without_reference() {
        RustType::Unit => "void".to_string(),
        RustType::Primitive(RustPrimitive::Bool) => "boolean".to_string(),
        RustType::Primitive(RustPrimitive::I64 | RustPrimitive::U64) => {
            "number | bigint".to_string()
        }
        RustType::Primitive(_) => "number".to_string(),
        RustType::String | RustType::Str => "string".to_string(),
        RustType::Option(inner) => format!("{} | null", dto_ts_type(inner)),
        RustType::Vec(inner) | RustType::Array { inner, .. } => array_type(dto_ts_type(inner)),
        RustType::Tuple(items) => format!(
            "[{}]",
            items.iter().map(dto_ts_type).collect::<Vec<_>>().join(", ")
        ),
        RustType::Result { ok, .. } => dto_ts_type(ok),
        RustType::Path(path) if matches!(path.last_segment(), Some("Box")) => path
            .args
            .first()
            .map(dto_ts_type)
            .unwrap_or_else(|| "unknown".to_string()),
        RustType::Path(path) if matches!(path.last_segment(), Some("HashMap" | "BTreeMap")) => path
            .args
            .get(1)
            .map(|value| format!("Record<string, {}>", dto_ts_type(value)))
            .unwrap_or_else(|| "Record<string, unknown>".to_string()),
        RustType::Path(path) => path
            .last_segment()
            .map(dto_ts_name)
            .unwrap_or_else(|| "unknown".to_string()),
        _ => "unknown".to_string(),
    }
}

pub(super) fn array_type(element: String) -> String {
    if element.contains(" | ") {
        format!("Array<{element}>")
    } else {
        format!("{element}[]")
    }
}
