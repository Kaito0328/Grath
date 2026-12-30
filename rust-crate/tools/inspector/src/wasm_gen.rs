mod conversion;
mod generics;
mod methods;
mod type_api;

use crate::codec::{
    is_matrix_type, rust_string_boundary_encoder, type_api_export_name, BoundaryMode, CodecPlan,
    CodecRegistry, RustType,
};
use crate::to_rust_ident;
use crate::types::{ApiReport, FunctionInfo, InspectorConfig, TypeApiInfo};
use anyhow::Result;
use conversion::{
    convert_arg_type, convert_return_type, ArgConversion, ErrConversion, RetConversion,
};
use generics::{extract_generic_inner, extract_result_ok_err, normalize_type_ident};
use methods::append_methods;
use std::collections::HashSet;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use type_api::append_type_api_wasm_exports;

// ★追加: 生成対象から除外する判定ロジック
fn should_skip(name: &str) -> bool {
    name.ends_with("Error") || name == "Token" || name == "Polynomial"
}

pub fn generate_wasm_lib(
    report: &ApiReport,
    output_path: &str,
    config: &InspectorConfig,
    target_crate: &str,
) -> Result<()> {
    let mut code = String::new();
    let target_crate_ident = to_rust_ident(target_crate);

    // ヘッダー
    code.push_str("// --- Auto-generated Wasm Wrapper ---\n");
    code.push_str("#![allow(non_snake_case)]\n");
    code.push_str("#![allow(unused_imports)]\n\n");
    code.push_str("use wasm_bindgen::prelude::*;\n");
    // DTO map boundaries are deserialized in the generated wrapper.  Import
    // both standard map types here so generated signatures do not depend on
    // a crate re-exporting its own collection imports.
    code.push_str("use std::collections::{BTreeMap, HashMap};\n");
    // For structured errors (code/message/details).  A target crate can also
    // export a module named `common` (for example, statistics), so bind the
    // external crate under a collision-free name before importing its prelude.
    code.push_str("extern crate common as grath_common;\n");
    code.push_str("use grath_common::prelude::*;\n");
    // Prelude が存在する場合だけ import する（全クレートに存在するとは限らない）
    let prelude_exists = {
        let base = Path::new("crates").join(target_crate).join("src");
        let has_file =
            base.join("prelude.rs").exists() || base.join("prelude").join("mod.rs").exists();
        let has_inline = base
            .join("lib.rs")
            .to_str()
            .and_then(|p| fs::read_to_string(p).ok())
            .is_some_and(|s| s.contains("mod prelude") || s.contains("pub mod prelude"));
        has_file || has_inline
    };
    if prelude_exists {
        code.push_str(&format!("use {}::prelude::*;\n", target_crate_ident));
    }

    // Crate root を use しておくことでパス解決しやすくする
    code.push_str(&format!("use {}::*;\n\n", target_crate_ident));

    code.push_str(
        "fn js_error_from_app_error(app: AppError) -> JsError {\n\
    let json = serde_json::to_string(&app)\n\
        .unwrap_or_else(|_| format!(\"{}: {}\", app.code, app.message));\n\
    JsError::new(&json)\n\
}\n\n",
    );

    code.push_str(
        "fn js_error_from_code_message(code: &str, message: String, details: Option<String>) -> JsError {\n\
    js_error_from_app_error(AppError::new(code.to_string(), message, details))\n\
}\n\n",
    );

    code.push_str(
        "fn js_error_from_to_app_error<E: ToAppError>(e: E, details: Option<String>) -> JsError {\n\
    js_error_from_app_error(e.to_app_error(details))\n\
}\n\n",
    );

    // Vec<T> support (comma-separated string encoding)
    code.push_str("use std::str::FromStr;\n\n");
    code.push_str("fn parse_csv_to_vec<T>(s: &str) -> std::result::Result<Vec<T>, JsError>\n");
    code.push_str("where\n    T: FromStr,\n    T::Err: ToString,\n{\n");
    code.push_str("    let s = s.trim();\n");
    code.push_str("    if s.is_empty() {\n        return Ok(Vec::new());\n    }\n");
    code.push_str(
        "    s.split(',')\n        .map(|p| p.trim())\n        .filter(|p| !p.is_empty())\n        .map(|p| p.parse::<T>().map_err(|e| JsError::new(&e.to_string())))\n        .collect::<std::result::Result<Vec<_>, _>>()\n}\n\n",
    );
    code.push_str(
        "fn vec_to_csv<T>(v: Vec<T>) -> String\nwhere\n    T: ToString,\n{\n    v.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(\",\")\n}\n\n",
    );
    code.push_str(
        "fn parse_from_str<T>(s: &str) -> std::result::Result<T, JsError>\nwhere\n    T: FromStr,\n    T::Err: ToString,\n{\n    s.parse::<T>().map_err(|e| JsError::new(&e.to_string()))\n}\n\n",
    );
    code.push_str(
        "fn encode_to_string<T>(value: T) -> String\nwhere\n    T: ToString,\n{\n    value.to_string()\n}\n\n",
    );

    // 生成する構造体のセット（存在確認用）
    // - `struct` があっても Display/FromStr が無いケースが多いので、
    //   wasm 側に露出する可能性が高い「pub な impl を持つ型」のみに絞る。
    let all_structs: HashSet<String> = report.structs.iter().map(|s| s.name.clone()).collect();
    let valid_structs: HashSet<String> = report
        .impl_blocks
        .iter()
        .filter(|b| all_structs.contains(&b.target_struct))
        .filter(|b| b.functions.iter().any(|f| f.visibility == "pub"))
        .map(|b| b.target_struct.clone())
        .filter(|name| !should_skip(name))
        .collect();

    // 1. 構造体のラッパー定義
    for strukt in &report.structs {
        if !valid_structs.contains(&strukt.name) {
            continue;
        }

        let wasm_struct_name = format!("Wasm{}", strukt.name);

        // --- 構造体定義 ---
        code.push_str("#[wasm_bindgen]\n");
        code.push_str(&format!(
            "pub struct {}(pub(crate) {});\n\n",
            wasm_struct_name, strukt.name
        ));

        // --- ブロック1: 内部用 (Rust間で使用、Wasmには公開しない) ---
        // ※ ここには #[wasm_bindgen] をつけない
        code.push_str(&format!("impl {} {{\n", wasm_struct_name));
        code.push_str(&format!(
            "    pub fn inner(&self) -> &{} {{ &self.0 }}\n",
            strukt.name
        ));
        code.push_str("}\n\n");

        // --- ブロック2: 公開用 (JSから呼ぶメソッド) ---
        // ※ ここに #[wasm_bindgen] をつける
        code.push_str("#[wasm_bindgen]\n");
        code.push_str(&format!("impl {} {{\n", wasm_struct_name));

        // toString メソッド
        code.push_str("    #[wasm_bindgen(js_name = toString)]\n");
        code.push_str("    pub fn to_string(&self) -> String {\n");
        // Avoid requiring Display/Debug/Serialize on every wrapped struct.
        code.push_str(&format!(
            "        stringify!({}).to_string()\n",
            strukt.name
        ));
        code.push_str("    }\n");
        code.push_str("}\n\n");
    }

    append_methods(&mut code, report, &valid_structs);
    append_type_api_wasm_exports(
        &mut code,
        report,
        &config.known_boundary_types,
        &config.known_dto_types,
    );

    let mut file = File::create(output_path)?;
    file.write_all(code.as_bytes())?;
    println!("Generated Wasm lib at: {}", output_path);
    Ok(())
}
