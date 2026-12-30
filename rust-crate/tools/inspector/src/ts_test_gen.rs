mod inputs;
#[cfg(test)]
mod tests;
mod type_api;

use crate::codec::{
    is_type_api_target, BoundaryCodec, BoundaryKind, BoundaryMode, CodecPlan, CodecRegistry,
    RustPrimitive, RustType,
};
use crate::notion::model::TestCaseYaml;
use crate::types::{ApiReport, FunctionArgInfo, FunctionInfo, TypeApiInfo};
use anyhow::Result;
use convert_case::{Case, Casing};
use inputs::{
    escape_ts_literal, generate_api_input_expr, generate_input_parser, is_json_string_expected,
    is_object_type, is_vec_like_return, parse_arg_type,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use type_api::render_type_api_case;

pub fn generate_ts_test(
    report: &ApiReport,
    yaml_path: &str,
    output_path: &str,
    target_crate: &str,
) -> Result<()> {
    generate_ts_test_with_boundary_types(report, yaml_path, output_path, target_crate, &[])
}

pub fn generate_ts_test_with_boundary_types(
    report: &ApiReport,
    yaml_path: &str,
    output_path: &str,
    target_crate: &str,
    known_boundary_types: &[String],
) -> Result<()> {
    if !Path::new(yaml_path).exists() {
        println!("No test cases found at {}, skipping test gen.", yaml_path);
        return Ok(());
    }
    let yaml_content = fs::read_to_string(yaml_path)?;
    let test_cases: Vec<TestCaseYaml> = serde_yaml::from_str(&yaml_content)?;

    // Keep generated test files stable across processes and platforms. HashMap
    // iteration order is randomized, which previously made CI re-order tests
    // even when the input YAML had not changed.
    let mut cases_by_func: BTreeMap<String, Vec<TestCaseYaml>> = BTreeMap::new();
    for case in test_cases {
        cases_by_func
            .entry(case.function.clone())
            .or_default()
            .push(case);
    }

    let is_dto_mode = crate::ts_gen::uses_legacy_dto(report);
    let ts_ns = crate::to_ts_ident(target_crate);
    let type_api_registry = CodecRegistry::for_report(report, known_boundary_types, &[]);

    let mut code = test_header(target_crate, &ts_ns, is_dto_mode);

    for (func_key, cases) in cases_by_func {
        let parts: Vec<&str> = func_key.split("::").collect();
        if parts.len() != 2 {
            anyhow::bail!("Invalid YAML function: {func_key}");
        }
        let struct_name = parts[0];
        let method_name = parts[1];

        if let Some(type_api) = report
            .type_apis
            .iter()
            .find(|api| api.api_struct == struct_name)
        {
            let Some(func_info) = type_api.functions.iter().find(|f| f.name == method_name) else {
                anyhow::bail!("Unknown YAML method: {func_key}");
            };
            code.push_str(&format!("  describe('{}', () => {{\n", func_key));
            for (idx, case) in cases.iter().enumerate() {
                render_type_api_case(
                    &mut code,
                    ts_ns.as_str(),
                    type_api,
                    func_info,
                    case,
                    idx,
                    &type_api_registry,
                );
            }
            code.push_str("  });\n\n");
            continue;
        }

        let func_opt = report
            .impl_blocks
            .iter()
            .filter(|b| b.target_struct == struct_name)
            .flat_map(|b| &b.functions)
            .find(|f| f.name == method_name);

        let Some(func_info) = func_opt else {
            anyhow::bail!("Unknown YAML function: {func_key}");
        };

        if is_dto_mode {
            let ts_method_name = method_name.to_case(Case::Camel);
            let func_call_name = format!(
                "{}{}Dto",
                struct_name.to_case(Case::Camel),
                ts_method_name.to_case(Case::Pascal)
            );

            code.push_str(&format!("  describe('{}', () => {{\n", func_key));
            for (idx, case) in cases.iter().enumerate() {
                code.push_str(&format!("    it('case {}', () => {{\n", idx + 1));
                let mut arg_vars = Vec::new();
                for (i, arg_def) in func_info.args.iter().enumerate() {
                    let input_val = if i < case.inputs.len() {
                        &case.inputs[i]
                    } else {
                        ""
                    };
                    let var_name = format!("arg{}", i);
                    let (type_name, _) = parse_arg_type(arg_def);

                    let init_expr =
                        generate_input_parser(type_name, input_val, target_crate, struct_name);
                    code.push_str(&format!("      const {} = {};\n", var_name, init_expr));
                    arg_vars.push(var_name);
                }
                let result_var = "result";
                code.push_str(&format!(
                    "      const {} = {}.{}({});\n",
                    result_var,
                    ts_ns,
                    func_call_name,
                    arg_vars.join(", ")
                ));

                let raw_ret = func_info.return_type.trim();
                if raw_ret == "()" {
                    code.push_str("      // Void return type\n");
                } else {
                    let ret_is_object = is_object_type(&func_info.return_type, report);
                    let escaped_expected = escape_ts_literal(&case.expected);
                    if ret_is_object {
                        let is_latex = case.expected.contains('\\');
                        let format_func = if is_latex {
                            format!("{}.{}ToLatexDto", ts_ns, struct_name.to_case(Case::Camel))
                        } else {
                            format!("{}.{}FormatDto", ts_ns, struct_name.to_case(Case::Camel))
                        };
                        code.push_str(&format!(
                            "      const formatted = {}({});\n",
                            format_func, result_var
                        ));
                        code.push_str(&format!(
                            "      expect(formatted).toBe(\"{}\");\n",
                            escaped_expected
                        ));
                    } else {
                        code.push_str(&format!(
                            "      expect(String({})).toBe(\"{}\");\n",
                            result_var, escaped_expected
                        ));
                    }
                }
                code.push_str("    });\n");
            }
            code.push_str("  });\n\n");
            continue;
        }

        // Api wrapper style: only generate tests for *Api structs.
        if !struct_name.ends_with("Api") {
            anyhow::bail!(
                "{yaml_path}: cannot generate TypeScript tests for {func_key}: \
                 expose the method on an *Api struct or register a type API"
            );
        }

        let wrapper_func = method_name.to_case(Case::Camel);
        code.push_str(&format!("  describe('{}', () => {{\n", func_key));

        for (idx, case) in cases.iter().enumerate() {
            code.push_str(&format!("    it('case {}', () => {{\n", idx + 1));
            let mut arg_vars = Vec::new();

            for (i, arg_def) in func_info.args.iter().enumerate() {
                let input_val = if i < case.inputs.len() {
                    &case.inputs[i]
                } else {
                    ""
                };
                let var_name = format!("arg{}", i);
                let (type_name, _) = parse_arg_type(arg_def);
                let init_expr = generate_api_input_expr(type_name, input_val);
                code.push_str(&format!("      const {} = {};\n", var_name, init_expr));
                arg_vars.push(var_name);
            }

            let result_var = "result";
            code.push_str(&format!(
                "      const {} = {}.{}({});\n",
                result_var,
                ts_ns,
                wrapper_func,
                arg_vars.join(", ")
            ));

            if func_info.return_type.trim() == "()" {
                code.push_str("      // Void return type\n");
            } else if func_info.return_type.trim() == "f64"
                && case.expected.parse::<f64>().is_ok_and(f64::is_finite)
            {
                // Match the Rust YAML runner's relative and absolute tolerances.
                let expected = escape_ts_literal(&case.expected);
                code.push_str(&format!("      const expected = Number(\"{expected}\");\n"));
                code.push_str("      expect(Number.isFinite(result)).toBe(true);\n");
                code.push_str("      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));\n");
            } else if is_vec_like_return(&func_info.return_type) {
                let escaped_expected = escape_ts_literal(&case.expected);
                code.push_str("      const out = Array.from(result as any).join(',');\n");
                code.push_str(&format!(
                    "      expect(out).toBe(\"{}\");\n",
                    escaped_expected
                ));
            } else if is_json_string_expected(&func_info.return_type, &case.expected) {
                let escaped_expected = escape_ts_literal(&case.expected);
                code.push_str(&format!(
                    "      expect(normalizeJsonNumbers(JSON.parse(String({})))).toEqual(normalizeJsonNumbers(JSON.parse(\"{}\")));\n",
                    result_var, escaped_expected
                ));
            } else {
                let escaped_expected = escape_ts_literal(&case.expected);
                code.push_str(&format!(
                    "      expect(String({})).toBe(\"{}\");\n",
                    result_var, escaped_expected
                ));
            }
            code.push_str("    });\n");
        }
        code.push_str("  });\n\n");
    }
    code.push_str("});\n");

    fs::write(output_path, code)?;
    println!("Generated TS tests at: {}", output_path);
    // Deleted the hardcoded generated algebraic tests (moved them to static tests dir in previous step).
    Ok(())
}

fn test_header(target_crate: &str, ts_ns: &str, is_dto_mode: bool) -> String {
    let mut code = String::new();
    code.push_str("/* eslint-disable */\n");
    if is_dto_mode {
        code.push_str("// --- Auto-generated TS Tests (DTO style) ---\n");
    } else {
        code.push_str("// --- Auto-generated TS Tests (Api wrapper style) ---\n");
    }
    code.push_str("import { describe, it, expect, beforeAll } from 'vitest';\n");
    code.push_str(&format!(
        "import * as {} from '../wrappers/{}';\n\n",
        ts_ns, ts_ns
    ));
    code.push_str("function normalizeJsonNumbers(value: unknown): unknown {\n");
    code.push_str("  if (typeof value === 'number') {\n");
    // Native Rust and WASM can differ in the final few IEEE-754 bits even
    // when they implement the same numerical algorithm. Twelve significant
    // digits preserves the meaningful result while avoiding flaky generated
    // integration tests from platform-level rounding differences.
    code.push_str("    return Number(value.toPrecision(12));\n");
    code.push_str("  }\n");
    code.push_str("  if (Array.isArray(value)) {\n");
    code.push_str("    return value.map((item) => normalizeJsonNumbers(item));\n");
    code.push_str("  }\n");
    code.push_str("  if (value && typeof value === 'object') {\n");
    code.push_str("    return Object.fromEntries(\n");
    code.push_str("      Object.entries(value as Record<string, unknown>).map(([key, item]) => [key, normalizeJsonNumbers(item)])\n");
    code.push_str("    );\n");
    code.push_str("  }\n");
    code.push_str("  return value;\n");
    code.push_str("}\n\n");
    code.push_str(&format!(
        "describe('{} wasm integration', () => {{\n",
        target_crate
    ));
    code.push_str("  beforeAll(async () => {\n");
    code.push_str("    const wasm = await import('wasm-lib');\n");
    code.push_str(&format!("    {}.setWasmFromWasmLib(wasm);\n", ts_ns));
    code.push_str("  });\n\n");

    code
}
