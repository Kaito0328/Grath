use super::*;
pub(super) fn render_type_api_case(
    code: &mut String,
    ts_ns: &str,
    type_api: &TypeApiInfo,
    func_info: &FunctionInfo,
    case: &TestCaseYaml,
    idx: usize,
    registry: &CodecRegistry,
) {
    code.push_str(&format!("    it('case {}', () => {{\n", idx + 1));

    let args = func_info.boundary_args();
    if args.len() != func_info.args.len() || args.iter().any(|arg| arg.is_receiver) {
        code.push_str("      // Skipped: incomplete structured argument metadata.\n");
        code.push_str("    });\n");
        return;
    }
    let first_arg_is_receiver = args
        .first()
        .is_some_and(|arg| is_type_api_target(type_api, &arg.rust_type));

    let start_index = if first_arg_is_receiver { 1 } else { 0 };
    if first_arg_is_receiver {
        let input = case.inputs.first().map(String::as_str).unwrap_or("");
        let dto_target = matches!(
            registry.classify_arg(&type_api.target_type),
            CodecPlan::Supported(ref codec) if matches!(codec.mode, BoundaryMode::Dto)
        );
        if dto_target {
            code.push_str(&format!(
                "      const receiver = {}.{}.fromDto({});\n",
                ts_ns, type_api.ts_name, input
            ));
        } else {
            code.push_str(&format!(
                "      const receiver = {}.{}.fromString(\"{}\");\n",
                ts_ns,
                type_api.ts_name,
                escape_ts_literal(input)
            ));
        }
    }

    let mut arg_vars = Vec::new();
    for (arg_index, arg) in args.iter().enumerate().skip(start_index) {
        let input_val = case.inputs.get(arg_index).map(String::as_str).unwrap_or("");
        let var_name = format!("arg{}", arg_index);
        let Some(init_expr) =
            generate_type_api_input_expr(arg, input_val, ts_ns, type_api, registry)
        else {
            code.push_str("      // Skipped: unsupported Type API test boundary.\n");
            code.push_str("    });\n");
            return;
        };
        code.push_str(&format!("      const {} = {};\n", var_name, init_expr));
        arg_vars.push(var_name);
    }

    let method = func_info.name.to_case(Case::Camel);
    let call = if first_arg_is_receiver {
        format!("receiver.{}({})", method, arg_vars.join(", "))
    } else {
        format!(
            "{}.{}.{}({})",
            ts_ns,
            type_api.ts_name,
            method,
            arg_vars.join(", ")
        )
    };

    if let Some(expected_error) = &case.expected_error {
        let code_literal = escape_ts_literal(&expected_error.code);
        let message_literal = escape_ts_literal(&expected_error.message);
        code.push_str("      let caught: unknown;\n      try {\n");
        code.push_str(&format!("        {};\n", call));
        code.push_str("      } catch (error) {\n        caught = error;\n      }\n");
        code.push_str("      expect(caught).toBeDefined();\n");
        code.push_str(&format!(
            "      expect(String(caught)).toContain(\"{}\");\n      expect(String(caught)).toContain(\"{}\");\n",
            code_literal, message_literal
        ));
    } else {
        code.push_str(&format!("      const result = {};\n", call));
        render_type_api_expectation(
            code,
            type_api,
            &func_info.boundary_return(),
            &case.expected,
            registry,
        );
    }
    code.push_str("    });\n");
}

fn generate_type_api_input_expr(
    arg: &FunctionArgInfo,
    input_val: &str,
    ts_ns: &str,
    type_api: &TypeApiInfo,
    registry: &CodecRegistry,
) -> Option<String> {
    if is_type_api_target(type_api, &arg.rust_type) {
        let CodecPlan::Supported(codec) = registry.classify_arg(&arg.rust_type) else {
            return None;
        };
        return if matches!(codec.mode, BoundaryMode::Dto) {
            Some(format!(
                "{}.{}.fromDto({})",
                ts_ns,
                type_api.ts_name,
                input_val.trim()
            ))
        } else {
            Some(format!(
                "{}.{}.fromString(\"{}\")",
                ts_ns,
                type_api.ts_name,
                escape_ts_literal(input_val)
            ))
        };
    }

    let CodecPlan::Supported(codec) = registry.classify_arg(&arg.rust_type) else {
        return None;
    };
    codec_input_expr(&arg.rust_type, &codec, input_val, registry)
}

fn codec_input_expr(
    ty: &RustType,
    codec: &BoundaryCodec,
    input: &str,
    registry: &CodecRegistry,
) -> Option<String> {
    if input.trim() == "null" && matches!(codec.kind, BoundaryKind::Option(_)) {
        return Some("null".to_string());
    }
    // Composite DTO values (tuples, fixed arrays, and maps included) already
    // have their JSON/TypeScript shape in YAML.  Passing that shape through
    // avoids each generator re-parsing Rust's nested type spelling.
    if matches!(codec.mode, BoundaryMode::Dto) {
        return Some(input.trim().to_string());
    }
    match ty.without_reference() {
        RustType::Primitive(RustPrimitive::I64 | RustPrimitive::U64) => {
            Some(format!("{}n", input.trim()))
        }
        RustType::Primitive(_) => Some(input.trim().to_string()),
        RustType::String | RustType::Str => Some(format!("\"{}\"", escape_ts_literal(input))),
        RustType::Vec(inner) => {
            if matches!(codec.mode, BoundaryMode::Dto) {
                return Some(input.trim().to_string());
            }
            let values = input
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| match inner.without_reference() {
                    RustType::Primitive(RustPrimitive::I64 | RustPrimitive::U64) => {
                        format!("{}n", value)
                    }
                    RustType::String | RustType::Str => format!("\"{}\"", escape_ts_literal(value)),
                    RustType::Primitive(_) => value.to_string(),
                    _ => format!("\"{}\"", escape_ts_literal(value)),
                })
                .collect::<Vec<_>>()
                .join(", ");
            let array = format!("[{}]", values);
            match codec.kind {
                BoundaryKind::TypedArray => match inner.without_reference() {
                    RustType::Primitive(RustPrimitive::F64) => {
                        Some(format!("new Float64Array({array})"))
                    }
                    RustType::Primitive(RustPrimitive::F32) => {
                        Some(format!("new Float32Array({array})"))
                    }
                    RustType::Primitive(RustPrimitive::U8) => {
                        Some(format!("new Uint8Array({array})"))
                    }
                    _ => None,
                },
                _ => Some(array),
            }
        }
        RustType::Option(inner) => {
            let CodecPlan::Supported(nested) = registry.classify_arg(inner) else {
                return None;
            };
            codec_input_expr(inner, &nested, input, registry)
        }
        RustType::Path(_) if matches!(codec.kind, BoundaryKind::StringBoundary) => {
            Some(format!("\"{}\"", escape_ts_literal(input)))
        }
        _ => None,
    }
}

fn render_type_api_expectation(
    code: &mut String,
    type_api: &TypeApiInfo,
    return_ty: &RustType,
    expected: &str,
    registry: &CodecRegistry,
) {
    let value_ty = match return_ty {
        RustType::Result { ok, .. } => ok.as_ref(),
        _ => return_ty,
    };
    if matches!(value_ty, RustType::Unit) {
        return;
    }
    let escaped_expected = escape_ts_literal(expected);
    match registry.classify_return(value_ty) {
        CodecPlan::Supported(codec) if matches!(codec.mode, BoundaryMode::Dto) => {
            let actual = if is_type_api_target(type_api, value_ty) {
                "result.toDto()"
            } else {
                "result"
            };
            code.push_str(&format!(
                "      expect(normalizeJsonNumbers({})).toEqual(normalizeJsonNumbers(JSON.parse(\"{}\")));\n",
                actual, escaped_expected
            ));
        }
        CodecPlan::Supported(codec)
            if matches!(
                codec.kind,
                BoundaryKind::TypedArray | BoundaryKind::PrimitiveArray
            ) =>
        {
            code.push_str("      const out = Array.from(result as any).join(',');\n");
            code.push_str(&format!(
                "      expect(out).toBe(\"{}\");\n",
                escaped_expected
            ));
        }
        CodecPlan::Supported(_) => {
            code.push_str(&format!(
                "      expect(String(result)).toBe(\"{}\");\n",
                escaped_expected
            ));
        }
        CodecPlan::Unsupported(reason) => {
            code.push_str(&format!(
                "      throw new Error(\"Unsupported Type API return boundary: {}\");\n",
                escape_ts_literal(&reason.reason)
            ));
        }
    }
}
