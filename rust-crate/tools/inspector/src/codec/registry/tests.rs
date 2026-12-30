use super::*;

fn supported_codec(plan: CodecPlan) -> BoundaryCodec {
    match plan {
        CodecPlan::Supported(codec) => codec,
        CodecPlan::Unsupported(reason) => panic!("unsupported: {}", reason.reason),
    }
}

#[test]
fn classifies_typed_arrays() {
    let registry = CodecRegistry::default();
    let codec = supported_codec(registry.classify_arg(&RustType::parse_str("Vec < f64 >")));
    assert_eq!(codec.ts_input_type, "Float64Array | number[]");
    assert_eq!(codec.wasm_arg_type, "Vec<f64>");
    assert_eq!(codec.kind, BoundaryKind::TypedArray);
}

#[test]
fn classifies_bigint_primitives_explicitly() {
    let registry = CodecRegistry::default();
    let codec = supported_codec(registry.classify_arg(&RustType::parse_str("u64")));
    assert_eq!(codec.ts_input_type, "number | bigint");
    assert_eq!(codec.ts_output_type, "bigint");
    assert_eq!(codec.kind, BoundaryKind::BigIntPrimitive);
}

#[test]
fn classifies_custom_types_as_string_boundary_when_registered() {
    let registry = CodecRegistry::new(["Matrix"]);
    let codec = supported_codec(registry.classify_arg(&RustType::parse_str("&Matrix<Rational>")));
    assert_eq!(codec.ts_input_type, "string");
    assert_eq!(codec.wasm_arg_type, "&str");
    assert!(codec.uses_fallible_decode);
}

#[test]
fn rejects_unregistered_custom_types() {
    let registry = CodecRegistry::default();
    let plan = registry.classify_arg(&RustType::parse_str("Matrix<Rational>"));
    assert!(!plan.is_supported());
    assert!(plan
        .unsupported_reason()
        .expect("reason")
        .contains("not registered"));
}

#[test]
fn self_is_supported_as_current_custom_type() {
    let registry = CodecRegistry::default();
    let codec = supported_codec(registry.classify_return(&RustType::parse_str("Self")));
    assert_eq!(codec.ts_output_type, "string");
    assert_eq!(codec.kind, BoundaryKind::StringBoundary);
}

#[test]
fn peels_result_to_ok_codec() {
    let registry = CodecRegistry::default();
    let codec = supported_codec(
        registry.classify_return(&RustType::parse_str("Result<Vec<u8>, CodingError>")),
    );
    assert_eq!(codec.ts_output_type, "Uint8Array");
    assert!(matches!(codec.kind, BoundaryKind::Result(_)));
}

#[test]
fn rejects_custom_type_vectors_until_their_element_codec_is_implemented() {
    let registry = CodecRegistry::new(["Matrix"]);
    let plan = registry.classify_arg(&RustType::parse_str("Vec<Matrix<Rational>>"));
    assert!(!plan.is_supported());
    assert!(plan
        .unsupported_reason()
        .expect("reason")
        .contains("Vec<custom type>"));
}

#[test]
fn explicit_dto_type_uses_jsvalue_for_nested_vectors_and_options() {
    let registry = CodecRegistry::with_dto_types(["Point"], ["Point"]);
    let codec = supported_codec(registry.classify_arg(&RustType::parse_str("Option<Vec<Point>>")));
    assert_eq!(codec.mode, BoundaryMode::Dto);
    assert_eq!(codec.wasm_arg_type, "JsValue");
    assert_eq!(codec.ts_input_type, "unknown[] | null");
}

#[test]
fn classifies_dto_tuple_array_and_string_key_map() {
    let registry = CodecRegistry::with_dto_types(["Point"], ["Point"]);
    for spelling in [
        "(Point, i32)",
        "[Point; 2]",
        "BTreeMap<String, Point>",
        "HashMap<String, Option<Vec<Point>>>",
    ] {
        let codec = supported_codec(registry.classify_arg(&RustType::parse_str(spelling)));
        assert_eq!(codec.mode, BoundaryMode::Dto, "{spelling}");
        assert_eq!(codec.wasm_arg_type, "JsValue", "{spelling}");
    }
}

#[test]
fn rejects_non_string_map_keys_and_result_arguments() {
    let registry = CodecRegistry::with_dto_types(["Point"], ["Point"]);
    let map = registry.classify_arg(&RustType::parse_str("BTreeMap<i32, Point>"));
    assert!(map
        .unsupported_reason()
        .expect("map reason")
        .contains("String keys"));

    let result = registry.classify_arg(&RustType::parse_str("Result<Point, AppError>"));
    assert!(result
        .unsupported_reason()
        .expect("Result reason")
        .contains("return-only"));
}
