use super::*;
pub(super) fn primitive_ts_input(primitive: &RustPrimitive) -> &'static str {
    if primitive.is_bigint_boundary() {
        "number | bigint"
    } else if matches!(primitive, RustPrimitive::Bool) {
        "boolean"
    } else {
        "number"
    }
}

pub(super) fn primitive_ts_output(primitive: &RustPrimitive) -> &'static str {
    if primitive.is_bigint_boundary() {
        "bigint"
    } else if matches!(primitive, RustPrimitive::Bool) {
        "boolean"
    } else {
        "number"
    }
}

pub(super) fn supported(
    ty: &RustType,
    ts_input_type: &str,
    ts_output_type: &str,
    wasm_arg_type: &str,
    wasm_return_type: &str,
    kind: BoundaryKind,
    uses_fallible_decode: bool,
) -> CodecPlan {
    let mode = match kind {
        BoundaryKind::StringBoundary => BoundaryMode::String,
        BoundaryKind::Dto => BoundaryMode::Dto,
        _ => BoundaryMode::Native,
    };
    CodecPlan::Supported(BoundaryCodec {
        rust_type: ty.clone(),
        ts_input_type: ts_input_type.to_string(),
        ts_output_type: ts_output_type.to_string(),
        wasm_arg_type: wasm_arg_type.to_string(),
        wasm_return_type: wasm_return_type.to_string(),
        kind,
        mode,
        uses_fallible_decode,
    })
}

pub(super) fn dto_supported(ty: &RustType, ts_input_type: &str, ts_output_type: &str) -> CodecPlan {
    supported(
        ty,
        ts_input_type,
        ts_output_type,
        "JsValue",
        "JsValue",
        BoundaryKind::Dto,
        true,
    )
}

pub(super) fn unsupported(ty: &RustType, reason: &str) -> CodecPlan {
    CodecPlan::Unsupported(UnsupportedReason {
        rust_type: ty.clone(),
        reason: reason.to_string(),
        recommendation: unsupported_recommendation(ty, reason),
    })
}

fn unsupported_recommendation(ty: &RustType, reason: &str) -> String {
    if reason.contains("custom type") || reason.contains("tuple") || reason.contains("array") {
        return "derive serde::Serialize and serde::Deserialize on a public DTO, then expose it through the DTO boundary; alternatively expose an explicit string facade".to_string();
    }
    if reason.contains("map") {
        return "model the map as a serde DTO (or a Vec of key/value DTOs) before exposing it"
            .to_string();
    }
    if matches!(ty, RustType::Unknown(_)) {
        return "replace the boundary type with a supported primitive, Vec, string facade, or serde DTO".to_string();
    }
    "use a supported native boundary type, an explicit string facade, or a serde DTO".to_string()
}
