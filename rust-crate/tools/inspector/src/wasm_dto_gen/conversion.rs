use super::*;
pub(super) fn dto_type_name(rust_type: &str) -> String {
    format!("{}Dto", rust_type)
}

pub(super) fn from_dto_fn_name(rust_type: &str) -> String {
    format!("{}_from_dto", rust_type.to_case(Case::Snake))
}

pub(super) fn to_dto_fn_name(rust_type: &str) -> String {
    format!("{}_to_dto", rust_type.to_case(Case::Snake))
}

pub(super) fn type_prefixes(target_struct: &str) -> (String, String) {
    let type_snake = target_struct.to_case(Case::Snake);
    let type_js_prefix = target_struct.to_case(Case::Camel);
    (type_snake, type_js_prefix)
}

pub(super) fn render_conversion_from_jsvalue(
    arg_name: &str,
    ty: &Ty,
    known_structs: &HashSet<String>,
) -> Option<(String, String)> {
    // Returns: (decode_stmt(s), rust_expr_for_call)
    match ty {
        Ty::I64 => Some((
            format!("{arg_name}_i64"),
            format!("i64_from_str({arg_name})?"),
        )),
        Ty::U64 => Some((
            format!("{arg_name}_u64"),
            format!("u64_from_str({arg_name})?"),
        )),
        Ty::String => Some((arg_name.to_string(), arg_name.to_string())),
        Ty::StrRef => Some((arg_name.to_string(), arg_name.to_string())),
        Ty::Bool => Some((arg_name.to_string(), arg_name.to_string())),
        Ty::SelfType => None,
        Ty::Named(name) if known_structs.contains(name) => {
            let dto = dto_type_name(name);
            let from = from_dto_fn_name(name);
            let decode = format!(
                "let {arg_name}_dto: {dto} = serde_wasm_bindgen::from_value({arg_name}_value).map_err(js_error_from_serde)?;\n    let {arg_name}_rust = {from}(&{arg_name}_dto)?;"
            );
            Some((decode, format!("{arg_name}_rust")))
        }
        Ty::Ref(inner) => {
            let (decode, call) = render_conversion_from_jsvalue(arg_name, inner, known_structs)?;
            Some((decode, format!("&{call}")))
        }
        Ty::MutRef(inner) => {
            let (decode, call) = render_conversion_from_jsvalue(arg_name, inner, known_structs)?;
            Some((decode, format!("&mut {call}")))
        }
        Ty::Vec(inner) => match inner.as_ref() {
            Ty::Named(n) if known_structs.contains(n) => {
                let dto = dto_type_name(n);
                let from = from_dto_fn_name(n);
                let decode = format!(
                        "let {arg_name}_dto: Vec<{dto}> = serde_wasm_bindgen::from_value({arg_name}_value).map_err(js_error_from_serde)?;\n    let {arg_name}_rust = {arg_name}_dto.iter().map({from}).collect::<Result<Vec<_>, _>>()?;"
                    );
                Some((decode, format!("{arg_name}_rust")))
            }
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn render_return_conversion(
    ret: &Ret,
    target_struct: &str,
    out_expr: &str,
    fallible: bool,
    known_structs: &HashSet<String>,
) -> Option<String> {
    let wrap_err = if fallible {
        ".map_err(|e| js_error_from_to_app_error(e, None))?"
    } else {
        ""
    };

    match ret {
        Ret::Unit => Some("Ok(())".to_string()),
        Ret::Bool | Ret::String => Some(format!("Ok({out_expr})")),
        Ret::I64 | Ret::U64 => Some(format!("Ok({out_expr}.to_string())")),
        Ret::SelfType => {
            let to_dto = to_dto_fn_name(target_struct);
            Some(format!(
                "serde_wasm_bindgen::to_value(&{to_dto}(&{out_expr})).map_err(js_error_from_serde)"
            ))
        }
        Ret::Named(name) if known_structs.contains(name) => {
            let to_dto = to_dto_fn_name(name);
            Some(format!(
                "serde_wasm_bindgen::to_value(&{to_dto}(&{out_expr})).map_err(js_error_from_serde)"
            ))
        }
        Ret::Result(inner) => {
            // Result<T>: map Err to JsError and then convert the Ok value.
            let inner_conv =
                render_return_conversion(inner, target_struct, "out", false, known_structs)?;
            Some(format!(
                "{{\n    let out = {out_expr}{wrap_err};\n    {inner_conv}\n}}"
            ))
        }
        _ => None,
    }
}
