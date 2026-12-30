use super::*;
pub(super) fn append_cases(
    code: &mut String,
    report: &ApiReport,
    selected_keys: &[String],
    dto_types: &HashSet<String>,
) {
    let mut key_to_func: HashMap<String, (usize, usize)> = HashMap::new();
    for (block_idx, block) in report.impl_blocks.iter().enumerate() {
        if should_skip_struct(&block.target_struct) {
            continue;
        }

        for (func_idx, func) in block.functions.iter().enumerate() {
            if !should_generate_function(func) {
                continue;
            }

            let func_key = format!("{}::{}", block.target_struct, func.name);
            key_to_func.insert(func_key, (block_idx, func_idx));
        }
    }

    for func_key in selected_keys {
        let Some((block_idx, func_idx)) = key_to_func.get(func_key).copied() else {
            code.push_str(&format!(
                "        \"{}\" => Err(format!(\"Unsupported function: {}\")),\n",
                func_key, func_key
            ));
            continue;
        };

        let block = &report.impl_blocks[block_idx];
        let func = &block.functions[func_idx];

        let mut args_setup = String::new();
        let mut args_call = String::new();
        let mut input_index = 0;

        let is_mut_method = func
            .args
            .iter()
            .any(|a| a.contains("mut") && a.contains("self"));
        let receiver_mut = if is_mut_method { "mut " } else { "" };

        for arg_def in &func.args {
            if arg_def.contains("self") {
                let self_type = &block.target_struct;
                args_setup.push_str(&format!(
                    "            let {}receiver = inputs[{}].parse::<{}>().map_err(|e| format!(\"Parse receiver error: {{}}\", e))?;\n",
                    receiver_mut, input_index, self_type
                ));
                input_index += 1;
                continue;
            }

            let type_info = extract_type_info(arg_def);
            let is_ref = type_info.is_ref;
            let mut type_name = type_info.name;

            if type_name == "Self" {
                type_name = block.target_struct.clone();
            }

            let type_name_compact = type_name.replace(' ', "");

            if is_dto_json_type(&type_name, dto_types) {
                args_setup.push_str(&format!(
                    "            let arg{}: {} = serde_json::from_str(&inputs[{}]).map_err(|e| format!(\"Parse DTO arg{} error: {{}}\", e))?;\n",
                    input_index, type_name, input_index, input_index
                ));
                if is_ref {
                    args_call.push_str(&format!("&arg{}, ", input_index));
                } else {
                    args_call.push_str(&format!("arg{}, ", input_index));
                }
                input_index += 1;
                continue;
            }

            if type_name_compact.starts_with("Vec<") && type_name_compact.ends_with('>') {
                args_setup.push_str(&format!(
                    "            let raw = inputs[{}].trim();
            let raw = raw.trim_start_matches('[').trim_end_matches(']');
            let arg{} = if raw.is_empty() {{
                Vec::new()
            }} else {{
                raw.split(',')
                    .map(|s| s.trim().parse())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|e| format!(\"Parse arg{} Vec error: {{}}\", e))?
            }};\n",
                    input_index, input_index, input_index
                ));
                if is_ref {
                    args_call.push_str(&format!("&arg{}, ", input_index));
                } else {
                    args_call.push_str(&format!("arg{}, ", input_index));
                }
            } else if type_name == "str" || type_name == "String" {
                args_setup.push_str(&format!(
                    "            let arg{} = inputs[{}].to_string();\n",
                    input_index, input_index
                ));
                if is_ref || type_name == "str" {
                    args_call.push_str(&format!("&arg{}, ", input_index));
                } else {
                    args_call.push_str(&format!("arg{}, ", input_index));
                }
            } else {
                args_setup.push_str(&format!(
                    "            let arg{} = inputs[{}].parse::<{}>().map_err(|e| format!(\"Parse arg{} error: {{}}\", e))?;\n",
                    input_index, input_index, type_name, input_index
                ));

                if is_ref {
                    args_call.push_str(&format!("&arg{}, ", input_index));
                } else {
                    args_call.push_str(&format!("arg{}, ", input_index));
                }
            }

            input_index += 1;
        }

        let raw_call = if func.args.first().is_some_and(|a| a.contains("self")) {
            format!(
                "receiver.{}({})",
                func.name,
                args_call.trim_end_matches(", ")
            )
        } else {
            format!(
                "{}::{}({})",
                block.target_struct,
                func.name,
                args_call.trim_end_matches(", ")
            )
        };

        let result_handling = if func.return_type == "()" {
            format!("{};\n            let result = receiver", raw_call)
        } else if func.return_type.contains("Result") {
            format!(
                "let result = {}.map_err(|e| format!(\"{{:?}}\", e))?",
                raw_call
            )
        } else {
            format!("let result = {}", raw_call)
        };

        let ok_value = if func.return_type == "()" {
            "result.to_string()".to_string()
        } else if is_dto_json_type(&func.return_type, dto_types) {
            "serde_json::to_string(&result).map_err(|e| e.to_string())?".to_string()
        } else if is_matrix_return_type(&func.return_type) {
            "matrix_to_compact(&result)".to_string()
        } else if is_vec_return_type(&func.return_type) {
            "vec_to_csv(&result)".to_string()
        } else {
            "result.to_string()".to_string()
        };

        code.push_str(&format!(
            r#"        "{key}" => {{
{args_setup}
            {result_handling};
            Ok({ok_value})
        }},
"#,
            key = func_key,
            args_setup = args_setup,
            result_handling = result_handling,
            ok_value = ok_value
        ));
    }
}
fn should_skip_struct(struct_name: &str) -> bool {
    if struct_name.ends_with("Error") {
        return true;
    }
    if struct_name.ends_with("Dto")
        || struct_name.ends_with("Request")
        || struct_name.ends_with("Response")
    {
        return true;
    }
    false
}

fn should_generate_function(func: &FunctionInfo) -> bool {
    if func.visibility != "pub" {
        return false;
    }
    true
}

struct TypeInfo {
    name: String,
    is_ref: bool,
}

fn extract_type_info(arg_def: &str) -> TypeInfo {
    let raw = if let Some(pos) = arg_def.find(':') {
        arg_def[pos + 1..].trim()
    } else {
        arg_def.trim()
    };
    let is_ref = raw.starts_with('&');
    let mut name = raw.trim_start_matches('&').trim().to_string();

    if name.starts_with("mut ") {
        name = name[4..].trim().to_string();
    }

    TypeInfo { name, is_ref }
}
