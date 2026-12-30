use super::*;
pub(super) fn render_type_api_wasm_interface(
    module_type_name: &str,
    apis: &[TypeApiInfo],
    registry: &CodecRegistry,
) -> String {
    let mut code = String::new();
    code.push_str("type TypeApiWasmBindings = {\n");
    for api in apis {
        for func in &api.functions {
            if func.visibility != "pub" {
                continue;
            }
            if let Some(signature) = render_type_api_wasm_signature(api, func, registry) {
                code.push_str(&signature);
            } else {
                eprintln!(
                    "[inspector] skipped Type API TypeScript binding {}::{}; see api-specs/*/unsupported for the boundary reason",
                    api.api_struct, func.name
                );
            }
        }
    }
    code.push_str("};\n\n");
    code.push_str(&format!(
        "function getTypeApiWasm(): {} & TypeApiWasmBindings {{\n    return getWasm() as {} & TypeApiWasmBindings;\n}}\n",
        module_type_name, module_type_name
    ));
    code.push_str(
        r#"
function normalizeDtoValue<T>(value: T): T {
    if (value instanceof Map) {
        return Object.fromEntries(Array.from(value.entries(), ([key, item]) => [String(key), normalizeDtoValue(item)])) as T;
    }
    if (Array.isArray(value)) {
        return value.map((item) => normalizeDtoValue(item)) as T;
    }
    if (value && typeof value === "object" && !ArrayBuffer.isView(value)) {
        return Object.fromEntries(Object.entries(value as Record<string, unknown>).map(([key, item]) => [key, normalizeDtoValue(item)])) as T;
    }
    return value;
}
"#,
    );
    code
}

fn render_type_api_wasm_signature(
    api: &TypeApiInfo,
    func: &FunctionInfo,
    registry: &CodecRegistry,
) -> Option<String> {
    let args = func.boundary_args();
    if args.len() != func.args.len() || args.iter().any(|arg| arg.is_receiver) {
        return None;
    }
    let is_instance = args
        .first()
        .is_some_and(|arg| is_type_api_target(api, &arg.rust_type));

    let public_args = if is_instance { &args[1..] } else { &args[..] };
    let mut wasm_args = Vec::new();

    if is_instance {
        let target_type = &args[0].rust_type;
        let CodecPlan::Supported(codec) = registry.classify_arg(target_type) else {
            return None;
        };
        wasm_args.push(format!("value: {}", codec.ts_input_type));
    }

    for arg in public_args {
        let CodecPlan::Supported(codec) = registry.classify_arg(&arg.rust_type) else {
            return None;
        };
        if matches!(codec.kind, BoundaryKind::StringBoundary) {
            wasm_args.push(format!("{}: string", arg.name));
        } else {
            wasm_args.push(format!(
                "{}: {}",
                arg.name,
                type_api_public_ts_type(&arg.rust_type, &codec, true)
            ));
        }
    }

    let ret_ty = func.boundary_return();
    let wasm_ret = type_api_wasm_return(api, &ret_ty, registry)?;
    let wasm_func = type_api_export_name(api, &func.name);

    Some(format!(
        "    {}({}): {};\n",
        wasm_func,
        wasm_args.join(", "),
        wasm_ret
    ))
}

fn type_api_wasm_return(
    api: &TypeApiInfo,
    ty: &RustType,
    registry: &CodecRegistry,
) -> Option<String> {
    let value_ty = match ty {
        RustType::Result { ok, .. } => ok.as_ref(),
        _ => ty,
    };
    if matches!(value_ty, RustType::Unit) {
        return Some("void".to_string());
    }
    if is_type_api_target(api, value_ty) {
        return match registry.classify_return(value_ty) {
            CodecPlan::Supported(codec) => Some(codec.ts_output_type),
            CodecPlan::Unsupported(_) => None,
        };
    }
    match registry.classify_return(value_ty) {
        CodecPlan::Supported(codec) if matches!(codec.kind, BoundaryKind::StringBoundary) => {
            Some("string".to_string())
        }
        CodecPlan::Supported(codec) => Some(type_api_public_ts_type(ty, &codec, false)),
        CodecPlan::Unsupported(_) => None,
    }
}
