use super::*;
pub(super) fn generate_legacy(
    report: &ApiReport,
    output_path: &Path,
    target_crate: &str,
    tera: &Tera,
) -> Result<()> {
    let mut known_structs = HashSet::new();
    let mut prefixes = Vec::new();
    for s in report.structs.iter().filter(|s| s.dto_candidate) {
        known_structs.insert(s.name.clone());
        if !s.name.ends_with("Error") && s.name != "Token" {
            prefixes.push((s.name.to_case(Case::Camel), s.name.clone()));
        }
    }

    // Prefer the serialized DTO over the domain type when a manual WASM boundary exists.
    let module = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../wasm/src")
        .join(format!("{}_dto.rs", crate::to_rust_ident(target_crate)));
    let wire_types = if module.try_exists()? {
        crate::parser::wasm_dto_types(&module)?
    } else {
        Vec::new()
    };
    known_structs.extend(wire_types.iter().map(|ty| ty.name.clone()));
    let mut type_defs = Vec::new();
    for s in report.structs.iter().filter(|s| s.dto_candidate) {
        if s.name.ends_with("Error") || s.name == "Token" {
            continue;
        }
        let name = dto_ts_name(&s.name);
        let boundary = wire_types.iter().find(|ty| ty.name == name).unwrap_or(s);
        type_defs.push(generate_ts_type_def(boundary, &known_structs));
    }

    // Parse wasm_lib.d.ts to find all dynamically generated and handcrafted Wasm exports
    let wasm_dts_path = resolve_wasm_dts_path(output_path.parent().unwrap_or(output_path));
    let wasm_dts_content = fs::read_to_string(wasm_dts_path).unwrap_or_default();
    let re = Regex::new(r"export function ([a-zA-Z0-9_]+)\((.*?)\): (.*?);").unwrap();

    let mut exported_funcs = Vec::new();
    let mut wrapper_funcs = Vec::new();

    for cap in re.captures_iter(&wasm_dts_content) {
        let js_name = cap[1].to_string();
        let args_str = cap[2].to_string();
        let ret_str = cap[3].to_string();

        // Check if this function belongs to one of our crate's structs
        let mut matched_struct = None;
        for (prefix, sname) in &prefixes {
            if js_name.starts_with(prefix) {
                matched_struct = Some((prefix.clone(), sname.clone()));
                break;
            }
        }

        if let Some((_prefix, sname)) = matched_struct {
            exported_funcs.push(js_name.clone());

            let ts_dto_type = dto_ts_name(&sname);

            let mut ts_args = Vec::new();
            let mut call_args = Vec::new();

            let args_split: Vec<&str> = args_str
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            for arg_raw in args_split {
                let parts: Vec<&str> = arg_raw.split(':').collect();
                if parts.len() == 2 {
                    let name = parts[0].trim();
                    let mut ty = parts[1].trim().to_string();

                    // Upgrade `any` to DTO type if it looks like a DTO
                    if ty == "any" {
                        // Just use the matched struct DTO type as a good fallback for generic `any` values
                        ty = ts_dto_type.clone();
                        if name.contains("terms")
                            || name.contains("factors")
                            || name.contains("array")
                        {
                            ty = format!("{}[]", ty);
                        }
                    }
                    if name.contains("numer")
                        || name.contains("denom")
                        || name.contains("n")
                        || name.contains("d")
                    {
                        if ty == "bigint" || ty == "number" {
                            ty = "number | string".to_string();
                        }
                    }

                    ts_args.push(format!("{}: {}", name, ty));
                    call_args.push(format!("{} as any", name));
                }
            }

            let mut ret_type = ret_str.trim().to_string();
            if ret_type == "any" {
                // Return type heuristics based on naming
                if js_name.contains("Format") || js_name.contains("ToLatex") {
                    ret_type = "string".to_string();
                } else if js_name.contains("Is") {
                    ret_type = "boolean".to_string();
                } else {
                    ret_type = ts_dto_type.clone();
                }
            }

            let call = if ret_type != "void" && ret_type != "unknown" {
                format!(
                    "return getWasm().{}({}) as unknown as {};",
                    js_name,
                    call_args.join(", "),
                    ret_type
                )
            } else {
                format!("getWasm().{}({});", js_name, call_args.join(", "))
            };

            let func_str = format!(
                "export function {}({}) {{\n  {}\n}}",
                js_name,
                ts_args.join(", "),
                call
            );
            wrapper_funcs.push(func_str);
        }
    }

    let module_type_name = format!("{}DtoModule", target_crate.to_case(Case::Pascal));
    let mut context = Context::new();
    context.insert("type_defs", &type_defs);
    context.insert("module_name", &module_type_name);
    context.insert("exported_funcs", &exported_funcs);
    context.insert("wrapper_funcs", &wrapper_funcs);

    let code = tera.render("wrapper", &context)?;
    fs::write(output_path, code)?;

    Ok(())
}
