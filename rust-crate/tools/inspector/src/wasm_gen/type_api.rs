use super::*;
pub(super) fn append_type_api_wasm_exports(
    code: &mut String,
    report: &ApiReport,
    known_boundary_types: &[String],
    known_dto_types: &[String],
) {
    if report.type_apis.is_empty() {
        return;
    }

    code.push_str("// --- Type API boundary functions ---\n");
    if report
        .type_apis
        .iter()
        .any(|api| is_matrix_type(&api.target_type))
    {
        code.push_str(
            "fn encode_matrix_to_string<T>(matrix: Matrix<T>) -> String\nwhere\n    T: ToString + Scalar,\n{\n    let mut rows = Vec::with_capacity(matrix.rows);\n    for r in 0..matrix.rows {\n        let mut cols = Vec::with_capacity(matrix.cols);\n        for c in 0..matrix.cols {\n            cols.push(matrix[(r, c)].to_string());\n        }\n        rows.push(cols.join(\",\"));\n    }\n    rows.join(\";\")\n}\n\n",
        );
    }
    let registry = CodecRegistry::for_report(report, known_boundary_types, known_dto_types);
    for api in &report.type_apis {
        for func in &api.functions {
            if func.visibility != "pub" {
                continue;
            }
            match render_type_api_wasm_function(api, func, &registry) {
                Ok(rendered) => {
                    code.push_str(&rendered);
                    code.push('\n');
                }
                Err(reason) => eprintln!(
                    "[inspector] skipped Type API WASM export {}::{}: {}",
                    api.api_struct, func.name, reason
                ),
            }
        }
    }
}

fn render_type_api_wasm_function(
    api: &TypeApiInfo,
    func: &FunctionInfo,
    registry: &CodecRegistry,
) -> std::result::Result<String, String> {
    let export_name = type_api_export_name(api, &func.name);
    let mut sig_args = Vec::new();
    let mut setup = Vec::new();
    let mut call_args = Vec::new();

    let args = func.boundary_args();
    if args.len() != func.args.len() {
        return Err("incomplete structured argument metadata".to_string());
    }
    for arg in args {
        if arg.is_receiver {
            return Err("Type API methods must be static".to_string());
        }
        let arg_ident = arg.name.trim_start_matches("mut ").to_string();
        let CodecPlan::Supported(codec) = registry.classify_arg(&arg.rust_type) else {
            let CodecPlan::Unsupported(reason) = registry.classify_arg(&arg.rust_type) else {
                unreachable!("codec plan changed between matches")
            };
            return Err(format!("argument '{}': {}", arg.name, reason.reason));
        };

        if matches!(codec.mode, BoundaryMode::String) {
            // Custom values retain the stable text boundary.  Their parser is
            // deliberately kept inside Rust, while primitives use wasm-bindgen
            // native values below.
            if matches!(arg.rust_type.without_reference(), RustType::Vec(_)) {
                return Err(format!(
                    "argument '{}': Vec<custom type> string boundaries are not implemented",
                    arg.name
                ));
            }
            sig_args.push(format!("{}: &str", arg_ident));
            setup.push(format!(
                "    let {0}_value: {1} = parse_from_str({0})?;",
                arg_ident,
                arg.rust_type.without_reference().canonical()
            ));
            call_args.push(format!("{}_value", arg_ident));
        } else if matches!(codec.mode, BoundaryMode::Dto) {
            sig_args.push(format!("{}_value: JsValue", arg_ident));
            setup.push(format!(
                "    let {0}: {1} = serde_wasm_bindgen::from_value({0}_value).map_err(|e| JsError::new(&e.to_string()))?;",
                arg_ident,
                arg.rust_type.without_reference().canonical()
            ));
            let call_arg = if arg.rust_type.is_mut_reference() {
                format!("&mut {}", arg_ident)
            } else if matches!(arg.rust_type, RustType::Reference { .. }) {
                format!("&{}", arg_ident)
            } else {
                arg_ident
            };
            call_args.push(call_arg);
        } else {
            sig_args.push(format!("{}: {}", arg_ident, codec.wasm_arg_type));
            let call_arg = if arg.rust_type.is_mut_reference() {
                sig_args.pop();
                sig_args.push(format!("mut {}: {}", arg_ident, codec.wasm_arg_type));
                format!("&mut {}", arg_ident)
            } else if matches!(arg.rust_type, RustType::Reference { .. }) {
                format!("&{}", arg_ident)
            } else {
                arg_ident
            };
            call_args.push(call_arg);
        }
    }

    let ret_ty = func.boundary_return();
    let (value_ty, is_result) = match &ret_ty {
        RustType::Result { ok, .. } => (ok.as_ref(), true),
        _ => (&ret_ty, false),
    };
    let CodecPlan::Supported(return_codec) = registry.classify_return(value_ty) else {
        let CodecPlan::Unsupported(reason) = registry.classify_return(value_ty) else {
            unreachable!("codec plan changed between matches")
        };
        return Err(format!("return value: {}", reason.reason));
    };
    let call = format!(
        "{}::{}({})",
        api.api_struct,
        func.name,
        call_args.join(", ")
    );
    let body = match value_ty {
        _ if matches!(return_codec.mode, BoundaryMode::Dto) => {
            if is_result {
                format!(
                    "    let out = {call}.map_err(|e| js_error_from_to_app_error(e, None))?;\n    serde_wasm_bindgen::to_value(&out).map_err(|e| JsError::new(&e.to_string()))"
                )
            } else {
                format!(
                    "    serde_wasm_bindgen::to_value(&{call}).map_err(|e| JsError::new(&e.to_string()))"
                )
            }
        }
        ty if matches!(return_codec.mode, BoundaryMode::String) => {
            let encoder = rust_string_boundary_encoder("out", ty);
            if is_result {
                format!(
                    "    let out = {call}.map_err(|e| js_error_from_to_app_error(e, None))?;\n    Ok({encoder})"
                )
            } else {
                let encoder = rust_string_boundary_encoder(&call, ty);
                format!("    Ok({encoder})")
            }
        }
        RustType::Unit => {
            if is_result {
                format!("    {call}.map_err(|e| js_error_from_to_app_error(e, None))")
            } else {
                format!("    {call};\n    Ok(())")
            }
        }
        _ if is_result => {
            format!(
                "    let out = {call}.map_err(|e| js_error_from_to_app_error(e, None))?;\n    Ok(out)"
            )
        }
        _ => format!("    Ok({call})"),
    };

    let ret_sig = format!(
        "std::result::Result<{}, JsError>",
        return_codec.wasm_return_type
    );

    let mut out = String::new();
    out.push_str("#[wasm_bindgen]\n");
    out.push_str(&format!(
        "pub fn {}({}) -> {} {{\n",
        export_name,
        sig_args.join(", "),
        ret_sig
    ));
    for line in setup {
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str(&body);
    out.push_str("\n}\n");
    Ok(out)
}
