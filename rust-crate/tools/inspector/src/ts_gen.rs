mod dto;
mod legacy;
mod mapping;
mod type_api;
mod wasm_interface;

use crate::codec::{
    is_type_api_target, type_api_export_name, BoundaryKind, BoundaryMode, CodecPlan, CodecRegistry,
    RustPrimitive, RustType,
};
use crate::types::{ApiReport, EnumVariantFields, FunctionInfo, StructInfo, TypeApiInfo};
use anyhow::Result;
use convert_case::{Case, Casing};
pub(crate) use dto::dto_ts_name;
use dto::{generate_enabled_dto_type_defs, generate_ts_type_def};
use legacy::generate_legacy;
use mapping::{is_i64_u64_like, rust_type_to_ts_wasm, type_api_public_ts_type};
use regex::Regex;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use type_api::render_type_api_class;
use wasm_interface::render_type_api_wasm_interface;

use crate::ts_api_gen::resolve_wasm_dts_path;
use tera::{Context, Tera};

pub(crate) fn uses_legacy_dto(report: &ApiReport) -> bool {
    report.crate_apis.is_empty()
        && report.type_apis.is_empty()
        && !has_public_api_bindings(report)
        && !report.impl_blocks.is_empty()
}

fn has_public_api_bindings(report: &ApiReport) -> bool {
    report.impl_blocks.iter().any(|b| {
        b.target_struct.ends_with("Api")
            && b.functions
                .iter()
                .any(|f| f.visibility == "pub" && !f.args.iter().any(|a| a.contains("self")))
    })
}

pub fn generate_ts_wrapper(
    report: &ApiReport,
    output_path: &str,
    target_crate: &str,
    known_boundary_types: &[String],
) -> Result<()> {
    let output_path = Path::new(output_path);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut tera = Tera::default();
    let template_wrapper = include_str!("../templates/ts_wrapper.tera");
    let template_stub = include_str!("../templates/ts_wrapper_stub.tera");
    tera.add_raw_template("wrapper", template_wrapper)?;
    tera.add_raw_template("stub", template_stub)?;

    if !uses_legacy_dto(report) {
        // For non-DTO crates, only overwrite when we can actually generate useful API bindings.
        // This avoids clobbering hand-written wrappers (e.g., statistics/linalg).
        if !has_public_api_bindings(report) {
            if output_path.exists() {
                return Ok(());
            }
            let mut context = Context::new();
            let module_type_name = format!("{}Module", target_crate.to_case(Case::Pascal));
            context.insert("module_name", &module_type_name);
            let code = tera.render("stub", &context)?;
            fs::write(output_path, code)?;
            return Ok(());
        }

        let module_type_name = format!("{}Module", target_crate.to_case(Case::Pascal));
        let mut code = String::new();
        code.push_str("/* eslint-disable */\n/* tslint:disable */\n");
        code.push_str("// --- Auto-generated TypeScript Wrapper (wasm class bindings) ---\n\n");
        code.push_str(&format!(
            "export type {} = typeof import(\"wasm-lib\");\n\n",
            module_type_name
        ));
        code.push_str(&format!(
            "let wasm: {} | null = null;\n\n",
            module_type_name
        ));
        code.push_str(&format!(
            "export function setWasm(module: {}) {{\n    wasm = module;\n}}\n\n",
            module_type_name
        ));
        code.push_str(&format!("export function setWasmFromWasmLib(wasmLib: unknown) {{\n    setWasm(wasmLib as {});\n}}\n\n", module_type_name));
        code.push_str(&format!(
            "function getWasm(): {} {{\n    if (!wasm) {{\n        throw new Error(\"wasm module is not set for {}. Call setWasmFromWasmLib() after wasm initialization.\");\n    }}\n    return wasm;\n}}\n\n",
            module_type_name,
            target_crate.to_case(Case::Pascal)
        ));

        if !report.type_apis.is_empty() {
            let type_api_registry = CodecRegistry::for_report(report, known_boundary_types, &[]);
            code.push_str(&generate_enabled_dto_type_defs(report));
            if report
                .structs
                .iter()
                .any(|item| item.dto_candidate && item.dto_enabled)
            {
                code.push('\n');
            }
            code.push_str(&render_type_api_wasm_interface(
                &module_type_name,
                &report.type_apis,
                &type_api_registry,
            ));
            code.push('\n');
            for api in &report.type_apis {
                code.push_str(&render_type_api_class(api, &type_api_registry));
                code.push('\n');
            }
        }

        for block in &report.impl_blocks {
            if !block.target_struct.ends_with("Api") {
                continue;
            }
            let wasm_class = format!("Wasm{}", block.target_struct);

            for func in &block.functions {
                if func.visibility != "pub" {
                    continue;
                }
                if func.args.iter().any(|a| a.contains("self")) {
                    continue;
                }

                let mut ts_args = Vec::new();
                let mut call_args = Vec::new();
                let mut ok = true;

                for arg_def in &func.args {
                    let parts: Vec<&str> = arg_def.splitn(2, ':').collect();
                    if parts.len() != 2 {
                        ok = false;
                        break;
                    }
                    let arg_name = parts[0].trim();
                    let rust_ty = parts[1].trim();
                    let Some(ts_ty) = rust_type_to_ts_wasm(rust_ty) else {
                        ok = false;
                        break;
                    };
                    let rust_norm = rust_ty.replace(' ', "");
                    let rust_last = rust_norm.rsplit("::").next().unwrap_or(&rust_norm);
                    if rust_last == "u64" || rust_last == "i64" {
                        ts_args.push(format!("{}: number | bigint", arg_name));
                        call_args.push(format!(
                            "(typeof {0} === \"bigint\" ? {0} : BigInt(Math.trunc(Number({0}))))",
                            arg_name
                        ));
                    } else {
                        ts_args.push(format!("{}: {}", arg_name, ts_ty));
                        call_args.push(arg_name.to_string());
                    }
                }
                if !ok {
                    continue;
                }

                let Some(ts_ret) = rust_type_to_ts_wasm(&func.return_type) else {
                    continue;
                };
                let ret_is_i64_u64 = is_i64_u64_like(&func.return_type);
                let ts_name = func.name.to_case(Case::Camel);
                code.push_str(&format!(
                    "export function {}({}): {} {{\n",
                    ts_name,
                    ts_args.join(", "),
                    ts_ret
                ));
                if ts_ret == "void" {
                    code.push_str(&format!(
                        "    getWasm().{}.{}({});\n",
                        wasm_class,
                        func.name,
                        call_args.join(", ")
                    ));
                    code.push_str("}\n\n");
                } else {
                    if ret_is_i64_u64 && ts_ret == "number" {
                        code.push_str(&format!(
                            "    return Number(getWasm().{}.{}({}));\n",
                            wasm_class,
                            func.name,
                            call_args.join(", ")
                        ));
                    } else {
                        code.push_str(&format!(
                            "    return getWasm().{}.{}({});\n",
                            wasm_class,
                            func.name,
                            call_args.join(", ")
                        ));
                    }
                    code.push_str("}\n\n");
                }
            }
        }

        fs::write(output_path, code)?;
        return Ok(());
    }

    generate_legacy(report, output_path, target_crate, &tera)
}
