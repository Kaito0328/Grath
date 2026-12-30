mod conversion;
mod exports;
mod signature;

use crate::types::ApiReport;
use anyhow::Result;
use conversion::{
    dto_type_name, from_dto_fn_name, render_conversion_from_jsvalue, render_return_conversion,
    to_dto_fn_name, type_prefixes,
};
use convert_case::{Case, Casing};
use exports::render_exports;
use regex::Regex;
use serde::Serialize;
use signature::{parse_named_arg, parse_receiver, parse_return_type, ReceiverKind, Ret, Ty};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct DtoExportGenReport {
    pub crate_name: String,
    pub dto_module_file: String,
    pub output_file: String,
    pub note_missing_dto_module: bool,
    pub note_patched_include: bool,
    pub generated: Vec<String>,
    pub skipped_collision: Vec<String>,
    pub skipped_unsupported: Vec<SkippedItem>,
}

#[derive(Debug, Serialize)]
pub struct SkippedItem {
    pub target_struct: String,
    pub function_name: String,
    pub reason: String,
}

fn scan_reserved_fn_names(dto_module_code: &str) -> HashSet<String> {
    let re = Regex::new(r"\bpub\s+fn\s+([A-Za-z_][A-Za-z0-9_]*)\b").unwrap();
    re.captures_iter(dto_module_code)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

fn ensure_exports_include(dto_module_path: &Path, crate_name: &str) -> Result<bool> {
    let include_line = format!("include!(\"{}_dto.exports.generated.rs\");", crate_name);
    let mut code = fs::read_to_string(dto_module_path)?;

    if code.contains(&include_line) {
        return Ok(false);
    }

    if !code.ends_with('\n') {
        code.push('\n');
    }
    code.push_str("\n// --- Generated exports from api-specs (auto) ---\n");
    code.push_str(&format!(
        "// The inspector pipeline writes this file at build time for '{crate_name}'.\n"
    ));
    code.push_str(&include_line);
    code.push('\n');
    fs::write(dto_module_path, code)?;
    Ok(true)
}

pub fn generate_wasm_dto_exports(
    report: &ApiReport,
    dto_module_file: &str,
    output_file: &str,
    crate_name: &str,
) -> Result<DtoExportGenReport> {
    let dto_module_path = Path::new(dto_module_file);
    if !dto_module_path.exists() {
        let report = DtoExportGenReport {
            crate_name: crate_name.to_string(),
            dto_module_file: dto_module_file.to_string(),
            output_file: output_file.to_string(),
            note_missing_dto_module: true,
            note_patched_include: false,
            generated: Vec::new(),
            skipped_collision: Vec::new(),
            skipped_unsupported: Vec::new(),
        };

        if let Some(parent) = Path::new(output_file).parent() {
            fs::create_dir_all(parent)?;
        }
        let report_path = format!("{}.report.json", output_file);
        fs::write(report_path, serde_json::to_string_pretty(&report)?)?;
        return Ok(report);
    }

    let dto_module_code = fs::read_to_string(dto_module_path)?;
    let reserved_fn_names = scan_reserved_fn_names(&dto_module_code);
    let note_patched_include = ensure_exports_include(dto_module_path, crate_name)?;

    let mut output = DtoExportGenReport {
        crate_name: crate_name.to_string(),
        dto_module_file: dto_module_file.to_string(),
        output_file: output_file.to_string(),
        note_missing_dto_module: false,
        note_patched_include,
        generated: Vec::new(),
        skipped_collision: Vec::new(),
        skipped_unsupported: Vec::new(),
    };
    let code = render_exports(report, crate_name, reserved_fn_names, &mut output);
    // Ensure output directory exists.
    if let Some(parent) = Path::new(output_file).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_file, code)?;

    let report_path = format!("{}.report.json", output_file);
    fs::write(report_path, serde_json::to_string_pretty(&output)?)?;

    Ok(output)
}
