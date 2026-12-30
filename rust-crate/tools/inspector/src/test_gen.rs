mod cases;
mod dispatcher;

use crate::types::{ApiReport, FunctionInfo, InspectorConfig};
use anyhow::Result;
use cases::append_cases;
pub use dispatcher::generate_dispatcher;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn is_vec_return_type(ret: &str) -> bool {
    let t = ret.trim().replace(' ', "");
    if t.starts_with("Vec<") {
        return true;
    }
    if t.starts_with("Result<Vec<") {
        return true;
    }
    false
}

fn is_matrix_return_type(ret: &str) -> bool {
    let t = ret.trim().replace(' ', "");
    t.starts_with("Matrix<")
        || t.starts_with("Result<Matrix<")
        || t.starts_with("std::result::Result<Matrix<")
}

fn compact_type(raw: &str) -> String {
    raw.replace(' ', "").replace("&mut", "").replace('&', "")
}

/// Returns true when a type is a DTO or a Vec/Option nesting whose leaf is an
/// explicitly DTO-enabled public type. The runner uses serde_json for this
/// path, while legacy string APIs retain their existing parsers.
fn is_dto_json_type(raw: &str, dto_types: &HashSet<String>) -> bool {
    let ty = compact_type(raw);
    let ty = if let Some(value) = ty.strip_prefix("Result<").and_then(|v| v.strip_suffix('>')) {
        value.split_once(',').map(|(ok, _)| ok).unwrap_or(value)
    } else {
        ty.as_str()
    };
    let mut current = ty;
    loop {
        if let Some(inner) = current
            .strip_prefix("Vec<")
            .and_then(|v| v.strip_suffix('>'))
        {
            current = inner;
            continue;
        }
        if let Some(inner) = current
            .strip_prefix("Option<")
            .and_then(|v| v.strip_suffix('>'))
        {
            current = inner;
            continue;
        }
        if let Some(inner) = current
            .strip_prefix('[')
            .and_then(|v| v.split_once(';').map(|(inner, _)| inner))
        {
            current = inner;
            continue;
        }
        break;
    }
    if dto_types.contains(current.rsplit("::").next().unwrap_or(current)) {
        return true;
    }
    // Tuple and map expressions are decoded as their complete serde JSON
    // shape when any component is an explicit DTO.
    dto_types.iter().any(|name| current.contains(name))
}

#[derive(Debug, Deserialize)]
struct YamlTestCase {
    function: String,
}

fn load_yaml_function_keys(target_crate: &str) -> Vec<String> {
    let yaml_path = Path::new("integration-tests")
        .join("test_cases")
        .join(format!("{}.yml", target_crate));
    let file = match File::open(&yaml_path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    let cases: Vec<YamlTestCase> = match serde_yaml::from_reader(file) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for c in cases {
        let key = c.function.trim().to_string();
        if key.is_empty() {
            continue;
        }
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}

pub fn generate_runner(
    report: &ApiReport,
    output_path: &str,
    config: &InspectorConfig,
    target_crate: &str,
) -> Result<()> {
    let mut code = String::new();
    let crate_ident = crate::to_rust_ident(target_crate);
    let selected_keys = load_yaml_function_keys(target_crate);
    let has_matrix_return = report
        .impl_blocks
        .iter()
        .flat_map(|block| &block.functions)
        .any(|func| is_matrix_return_type(&func.return_type));
    let dto_types: HashSet<String> = report
        .structs
        .iter()
        .filter(|item| item.dto_candidate && item.dto_enabled)
        .map(|item| item.name.clone())
        .collect();

    code.push_str("// --- Auto-generated Test Runner ---\n");

    // ★修正: test_runner が Some の場合のみ処理する
    if let Some(runner_config) = &config.test_runner {
        // Attributes
        for attr in &runner_config.extra_attributes {
            code.push_str(&format!("{}\n", attr));
        }
    }
    code.push('\n');

    // クレートのインポート
    let prelude_exists = {
        let base = Path::new("crates").join(target_crate).join("src");
        let has_file =
            base.join("prelude.rs").exists() || base.join("prelude").join("mod.rs").exists();
        let has_inline = base
            .join("lib.rs")
            .to_str()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .is_some_and(|s| s.contains("mod prelude") || s.contains("pub mod prelude"));
        has_file || has_inline
    };
    if prelude_exists {
        code.push_str(&format!("use {}::prelude::*;\n", crate_ident));
    }
    code.push_str(&format!("use {}::*;\n", crate_ident));
    // Composite DTO signatures may spell standard map types directly.  The
    // generated integration runner must not rely on the target crate having
    // re-exported those imports.
    code.push_str("use std::collections::{BTreeMap, HashMap};\n");

    // ★修正: Imports
    if let Some(runner_config) = &config.test_runner {
        for imp in &runner_config.imports {
            code.push_str(&format!("use {};\n", imp));
        }
    }

    code.push_str(
        r#"

fn vec_to_csv<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}
"#,
    );

    if has_matrix_return {
        code.push_str(
            r#"

fn matrix_to_compact<T: ToString + Scalar>(m: &Matrix<T>) -> String {
    let mut rows = Vec::with_capacity(m.rows);
    for r in 0..m.rows {
        let mut cols = Vec::with_capacity(m.cols);
        for c in 0..m.cols {
            cols.push(m[(r, c)].to_string());
        }
        rows.push(cols.join(","));
    }
    rows.join(";")
}
"#,
        );
    }

    code.push_str(
        r#"
pub fn run_dynamic_test(func_key: &str, inputs: &[String]) -> std::result::Result<String, String> {
    match func_key {
"#,
    );

    append_cases(&mut code, report, &selected_keys, &dto_types);
    code.push_str(
        r#"        _ => Err(format!("Unknown function: {}", func_key)),
    }
}
"#,
    );

    let mut file = File::create(output_path)?;
    file.write_all(code.as_bytes())?;
    println!("Generated runner at: {}", output_path);
    Ok(())
}
