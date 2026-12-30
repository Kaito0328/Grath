use super::*;
pub(super) fn append_methods(
    code: &mut String,
    report: &ApiReport,
    valid_structs: &HashSet<String>,
) {
    // 2. 実装ブロック
    for block in &report.impl_blocks {
        if !valid_structs.contains(&block.target_struct) {
            continue;
        }

        let wasm_struct_name = format!("Wasm{}", block.target_struct);

        // 一時バッファにメソッド定義を溜める
        let mut block_code = String::new();
        let mut has_methods = false;

        for func in &block.functions {
            if func.visibility != "pub" {
                continue;
            }

            // --- 引数解析 ---
            let mut args_def = Vec::new();
            let mut args_call = Vec::new();
            let mut prelude_lines: Vec<String> = Vec::new();
            let mut needs_fallible = false;
            let mut skip_func = false;

            for arg in &func.args {
                // ... (既存の引数解析ロジック) ...
                // 変更なし
                if !arg.contains(':') {
                    if arg.contains("self") {
                        if arg.contains('&') {
                            if arg.contains("mut") {
                                args_def.push("&mut self".to_string());
                            } else {
                                args_def.push("&self".to_string());
                            }
                        } else {
                            args_def.push("self".to_string());
                        }
                        continue;
                    }
                }

                let parts: Vec<&str> = arg.splitn(2, ':').collect();
                if parts.len() != 2 {
                    continue;
                }
                let arg_name_raw = parts[0].trim();
                let arg_name = arg_name_raw.trim_start_matches("mut ").trim();
                let raw_type = parts[1].trim();

                // Vec<T> is encoded as comma-separated string across the JS boundary.
                let raw_no_space = raw_type.replace(' ', "");
                if raw_no_space.starts_with("Vec<") && raw_no_space.ends_with('>') {
                    let inner = raw_no_space[4..raw_no_space.len() - 1].to_string();

                    // Prefer typed-array boundary for primitive numeric vectors.
                    // wasm-bindgen maps `Vec<f64>` <-> `Float64Array`, `Vec<f32>` <-> `Float32Array`, `Vec<u8>` <-> `Uint8Array`.
                    if inner == "f64" || inner == "f32" || inner == "u8" {
                        args_def.push(format!("{}: Vec<{}>", arg_name, inner));
                        args_call.push(arg_name.to_string());
                        continue;
                    }

                    // Only support Vec of primitives or known structs.
                    let inner_ok = match inner.as_str() {
                        "i64" | "u64" | "i32" | "u32" | "f64" | "f32" | "bool" | "usize"
                        | "isize" => true,
                        "String" | "str" => true,
                        "Self" => true,
                        _ => valid_structs.contains(&inner),
                    };
                    if !inner_ok {
                        skip_func = true;
                        break;
                    }

                    // wasm signature takes &str; we parse into Vec<Inner> before calling the real API.
                    args_def.push(format!("{}: &str", arg_name));
                    let vec_var = format!("{}_vec", arg_name);
                    let parse_target = if inner == "Self" {
                        block.target_struct.clone()
                    } else {
                        inner.clone()
                    };
                    prelude_lines.push(format!(
                        "        let {}: Vec<{}> = parse_csv_to_vec::<{}>({})?;",
                        vec_var, parse_target, parse_target, arg_name
                    ));
                    args_call.push(vec_var);
                    needs_fallible = true;
                    continue;
                }

                if arg_name_raw == "self" || arg_name_raw == "mut self" {
                    if raw_type.contains('&') {
                        if raw_type.contains("mut") {
                            args_def.push("&mut self".to_string());
                        } else {
                            args_def.push("&self".to_string());
                        }
                    } else {
                        args_def.push("self".to_string());
                    }
                    continue;
                }

                let (wasm_type, conversion) =
                    convert_arg_type(raw_type, &wasm_struct_name, valid_structs);

                if wasm_type.is_empty() {
                    skip_func = true;
                    break;
                }
                args_def.push(format!("{}: {}", arg_name, wasm_type));
                args_call.push(match conversion {
                    ArgConversion::None => arg_name.to_string(),
                    ArgConversion::InnerRef => format!("{}.inner()", arg_name),
                    ArgConversion::InnerMove => format!("{}.0", arg_name),
                    ArgConversion::InnerClone => format!("{}.inner().clone()", arg_name),
                });
            }

            if skip_func {
                continue;
            }

            // --- 戻り値解析 ---
            let (ret_type, ret_conv) =
                convert_return_type(&func.return_type, &wasm_struct_name, valid_structs);

            if ret_type.is_empty() {
                continue;
            }

            // --- 生成 ---
            has_methods = true;
            let is_result_ret =
                ret_type.starts_with("std::result::Result") || ret_type.starts_with("Result<");
            let sig_ret_type = if needs_fallible && !is_result_ret {
                if ret_type == "()" {
                    "std::result::Result<(), JsError>".to_string()
                } else {
                    format!("std::result::Result<{}, JsError>", ret_type)
                }
            } else {
                ret_type.clone()
            };

            block_code.push_str(&format!(
                "    pub fn {}({}) -> {} {{\n",
                func.name,
                args_def.join(", "),
                sig_ret_type
            ));

            for line in &prelude_lines {
                block_code.push_str(line);
                block_code.push('\n');
            }

            let self_call = if func.args.first().is_some_and(|a| a.contains("self")) {
                format!("self.0.{}({})", func.name, args_call.join(", "))
            } else {
                format!(
                    "{}::{}({})",
                    block.target_struct,
                    func.name,
                    args_call.join(", ")
                )
            };

            let body_expr = match ret_conv {
                RetConversion::None => self_call,
                RetConversion::Wrap(wrapper) => format!("{}({})", wrapper, self_call),
                RetConversion::ResultWrap(wrapper, err_conv) => {
                    let err_map = match err_conv {
                        ErrConversion::ToAppError => {
                            "js_error_from_to_app_error(e, None)".to_string()
                        }
                        ErrConversion::DebugString => {
                            "JsError::new(&format!(\"{:?}\", e))".to_string()
                        }
                    };
                    format!("{}.map({}).map_err(|e| {})", self_call, wrapper, err_map)
                }
                RetConversion::ResultSimple(err_conv) => {
                    let err_map = match err_conv {
                        ErrConversion::ToAppError => {
                            "js_error_from_to_app_error(e, None)".to_string()
                        }
                        ErrConversion::DebugString => {
                            "JsError::new(&format!(\"{:?}\", e))".to_string()
                        }
                    };
                    format!("{}.map_err(|e| {})", self_call, err_map)
                }
                RetConversion::VecToCsv => format!("vec_to_csv({})", self_call),
            };

            if needs_fallible && !is_result_ret {
                if ret_type == "()" {
                    block_code.push_str(&format!("        {};\n", body_expr));
                    block_code.push_str("        Ok(())\n");
                } else {
                    block_code.push_str(&format!("        Ok({})\n", body_expr));
                }
            } else {
                block_code.push_str(&format!("        {}\n", body_expr));
            }
            block_code.push_str("    }\n");
        }

        // メソッドが1つ以上ある場合のみ、implブロックを出力
        if has_methods {
            code.push_str("#[wasm_bindgen]\n");
            code.push_str(&format!("impl {} {{\n", wasm_struct_name));
            code.push_str(&block_code);
            code.push_str("}\n\n");
        }
    }
}
