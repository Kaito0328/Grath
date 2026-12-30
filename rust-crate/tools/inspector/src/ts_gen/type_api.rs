use super::*;
pub(super) fn render_type_api_class(api: &TypeApiInfo, registry: &CodecRegistry) -> String {
    let mut code = String::new();
    let target_is_dto = matches!(
        registry.classify_arg(&api.target_type),
        CodecPlan::Supported(ref codec) if matches!(codec.mode, BoundaryMode::Dto)
    );
    let dto_type = api
        .target_type
        .base_ident()
        .map(dto_ts_name)
        .unwrap_or_else(|| dto_ts_name(&api.ts_name));
    code.push_str(&format!("export class {} {{\n", api.ts_name));
    if target_is_dto {
        code.push_str(&format!(
            "    private constructor(private readonly raw: {}) {{}}\n\n",
            dto_type
        ));
        code.push_str(&format!(
            "    static fromDto(value: {}): {} {{\n        return new {}(value);\n    }}\n\n",
            dto_type, api.ts_name, api.ts_name
        ));
        code.push_str(&format!(
            "    toDto(): {} {{\n        return this.raw;\n    }}\n\n",
            dto_type
        ));
    } else {
        code.push_str("    private constructor(private readonly raw: string) {}\n\n");
        code.push_str(&format!(
            "    static fromString(value: string): {} {{\n        return new {}(value);\n    }}\n\n",
            api.ts_name, api.ts_name
        ));
        code.push_str("    toString(): string {\n        return this.raw;\n    }\n\n");
    }

    for func in &api.functions {
        if func.visibility != "pub" {
            continue;
        }
        if let Some(method) = render_type_api_method(api, func, registry) {
            code.push_str(&method);
            code.push('\n');
        } else {
            eprintln!(
                "[inspector] skipped Type API TypeScript method {}::{}; see api-specs/*/unsupported for the boundary reason",
                api.api_struct, func.name
            );
        }
    }

    code.push_str("}\n");
    code
}

fn render_type_api_method(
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
    let mut ts_args = Vec::new();
    let mut call_args = Vec::new();
    let target_is_dto = matches!(
        registry.classify_arg(&api.target_type),
        CodecPlan::Supported(ref codec) if matches!(codec.mode, BoundaryMode::Dto)
    );

    if is_instance {
        call_args.push("this.raw".to_string());
    }

    for arg in public_args {
        if is_type_api_target(api, &arg.rust_type) {
            ts_args.push(format!("{}: {}", arg.name, api.ts_name));
            call_args.push(if target_is_dto {
                format!("{}.toDto()", arg.name)
            } else {
                format!("{}.toString()", arg.name)
            });
        } else {
            let CodecPlan::Supported(codec) = registry.classify_arg(&arg.rust_type) else {
                return None;
            };
            ts_args.push(format!(
                "{}: {}",
                arg.name,
                type_api_public_ts_type(&arg.rust_type, &codec, true)
            ));
            let call_arg = if matches!(codec.kind, BoundaryKind::BigIntPrimitive) {
                format!(
                    "typeof {0} === \"bigint\" ? {0} : BigInt(Math.trunc({0}))",
                    arg.name
                )
            } else {
                arg.name.clone()
            };
            call_args.push(call_arg);
        }
    }

    let ret_ty = func.boundary_return();
    let (ts_ret, wrap_return) = type_api_ts_return(api, &ret_ty, registry)?;
    let dto_nullable_return = matches!(
        match &ret_ty {
            RustType::Result { ok, .. } => ok.as_ref(),
            other => other,
        },
        RustType::Option(_)
    ) && matches!(registry.classify_return(&ret_ty), CodecPlan::Supported(ref codec) if matches!(codec.mode, BoundaryMode::Dto));
    let dto_return = matches!(
        registry.classify_return(&ret_ty),
        CodecPlan::Supported(ref codec) if matches!(codec.mode, BoundaryMode::Dto)
    );
    let wasm_func = type_api_export_name(api, &func.name);
    let ts_name = func.name.to_case(Case::Camel);
    let prefix = if is_instance { "" } else { "static " };

    let mut code = String::new();
    code.push_str(&format!(
        "    {}{}({}): {} {{\n",
        prefix,
        ts_name,
        ts_args.join(", "),
        ts_ret
    ));
    match wrap_return {
        TypeApiReturnWrap::Class => {
            let factory = if target_is_dto {
                "fromDto"
            } else {
                "fromString"
            };
            let value = if dto_return {
                format!(
                    "normalizeDtoValue(getTypeApiWasm().{}({}))",
                    wasm_func,
                    call_args.join(", ")
                )
            } else {
                format!("getTypeApiWasm().{}({})", wasm_func, call_args.join(", "))
            };
            code.push_str(&format!(
                "        return {}.{}({});\n",
                api.ts_name, factory, value
            ));
        }
        TypeApiReturnWrap::String => {
            code.push_str(&format!(
                "        return getTypeApiWasm().{}({});\n",
                wasm_func,
                call_args.join(", ")
            ));
        }
        TypeApiReturnWrap::Native => {
            if dto_nullable_return {
                code.push_str(&format!(
                    "        return (normalizeDtoValue(getTypeApiWasm().{}({})) ?? null) as {};\n",
                    wasm_func,
                    call_args.join(", "),
                    ts_ret
                ));
            } else if dto_return {
                code.push_str(&format!(
                    "        return normalizeDtoValue(getTypeApiWasm().{}({}));\n",
                    wasm_func,
                    call_args.join(", ")
                ));
            } else {
                code.push_str(&format!(
                    "        return getTypeApiWasm().{}({});\n",
                    wasm_func,
                    call_args.join(", ")
                ));
            }
        }
        TypeApiReturnWrap::Void => {
            code.push_str(&format!(
                "        getTypeApiWasm().{}({});\n",
                wasm_func,
                call_args.join(", ")
            ));
        }
    }
    code.push_str("    }\n");
    Some(code)
}

enum TypeApiReturnWrap {
    Class,
    String,
    Native,
    Void,
}

fn type_api_ts_return(
    api: &TypeApiInfo,
    ty: &RustType,
    registry: &CodecRegistry,
) -> Option<(String, TypeApiReturnWrap)> {
    match ty {
        RustType::Result { ok, .. } => type_api_ts_return(api, ok, registry),
        RustType::Unit => Some(("void".to_string(), TypeApiReturnWrap::Void)),
        _ if is_type_api_target(api, ty) => Some((api.ts_name.clone(), TypeApiReturnWrap::Class)),
        _ => match registry.classify_return(ty) {
            CodecPlan::Supported(codec) if matches!(codec.kind, BoundaryKind::StringBoundary) => {
                Some(("string".to_string(), TypeApiReturnWrap::String))
            }
            CodecPlan::Supported(codec) => Some((
                type_api_public_ts_type(ty, &codec, false),
                TypeApiReturnWrap::Native,
            )),
            CodecPlan::Unsupported(_) => None,
        },
    }
}
