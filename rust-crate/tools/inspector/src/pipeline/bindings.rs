use super::*;
use convert_case::Casing;
use inspector_lib::{discover_targets, to_ts_ident};
const GENERATED_BINDINGS_BEGIN: &str = "// <inspector:wasm-bindings>";
const GENERATED_BINDINGS_END: &str = "// </inspector:wasm-bindings>";
const GENERATED_BIND_CALLS_BEGIN: &str = "\t// <inspector:wasm-bind-calls>";
const GENERATED_BIND_CALLS_END: &str = "\t// </inspector:wasm-bind-calls>";
const GENERATED_TYPE_API_EXPORTS_BEGIN: &str = "// <inspector:type-api-exports>";
const GENERATED_TYPE_API_EXPORTS_END: &str = "// </inspector:type-api-exports>";
const GENERATED_SAFE_API_EXPORTS_BEGIN: &str = "// <inspector:generated-api-exports>";
const GENERATED_SAFE_API_EXPORTS_END: &str = "// </inspector:generated-api-exports>";

fn wrapper_targets(sdk_root: &Path) -> Vec<String> {
    let wrappers_dir = sdk_root.join("src/wrappers");
    let mut targets = discover_targets(DEFAULT_CRATES_DIR, &[]);
    targets.retain(|target| {
        wrappers_dir
            .join(format!("{}.ts", to_ts_ident(target)))
            .exists()
    });

    targets
}

/// Re-export generated safe APIs from the package root without making the
/// static SDK template depend on files that only exist after generation.
pub(crate) fn sync_sdk_generated_api_exports(sdk_root: &Path) -> Result<()> {
    let path = sdk_root.join("src/index.ts");
    let content = fs::read_to_string(&path)?;
    let api_dir = sdk_root.join("src/api");
    let generated_exports = [
        (
            "algebraicApi.ts",
            "export * as algebraicClasses from \"./api/algebraicApi\";",
        ),
        (
            "runtime.ts",
            "export * as apiRuntime from \"./api/runtime\";",
        ),
    ];
    let exports = generated_exports
        .iter()
        .filter_map(|(file_name, export)| api_dir.join(file_name).exists().then_some(*export))
        .collect::<Vec<_>>();
    let body = if exports.is_empty() {
        "\n".to_string()
    } else {
        format!("\n{}\n", exports.join("\n"))
    };
    let updated = replace_generated_block(
        &content,
        GENERATED_SAFE_API_EXPORTS_BEGIN,
        GENERATED_SAFE_API_EXPORTS_END,
        &body,
    )?;
    fs::write(&path, updated)?;
    println!("Synchronized generated SDK API exports at {:?}", path);
    Ok(())
}

pub(crate) fn sync_sdk_wasm_bindings(sdk_root: &Path) -> Result<()> {
    let path = sdk_root.join("src/index.ts");
    let content = fs::read_to_string(&path)?;
    let targets = wrapper_targets(sdk_root);

    let exports = targets
        .iter()
        .map(|target| {
            let ts = to_ts_ident(target);
            let name = ts.to_case(convert_case::Case::Pascal);
            format!(
                "export {{ setWasmFromWasmLib as set{}Wasm }} from \"./wrappers/{}\";",
                name, ts
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let imports = targets
        .iter()
        .map(|target| {
            let ts = to_ts_ident(target);
            let name = ts.to_case(convert_case::Case::Pascal);
            format!(
                "import {{ setWasmFromWasmLib as set{}WasmFromWasmLib }} from \"./wrappers/{}\";",
                name, ts
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let binding_body = format!("\n{}\n\n{}\n", exports, imports);
    let updated = replace_generated_block(
        &content,
        GENERATED_BINDINGS_BEGIN,
        GENERATED_BINDINGS_END,
        &binding_body,
    )?;
    let calls = targets
        .iter()
        .map(|target| {
            let name = to_ts_ident(target).to_case(convert_case::Case::Pascal);
            format!("\tset{}WasmFromWasmLib(wasmLib);", name)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let updated = replace_generated_block(
        &updated,
        GENERATED_BIND_CALLS_BEGIN,
        GENERATED_BIND_CALLS_END,
        &format!("\n{}\n", calls),
    )?;
    fs::write(&path, updated)?;
    println!("Synchronized SDK WASM bindings at {:?}", path);
    Ok(())
}

/// Re-export generated Type API classes and their DTO types from the package
/// root.  UI code can therefore use a stable SDK import rather than reaching
/// into generated wrapper paths or handling WASM binding itself.
pub(crate) fn sync_sdk_type_api_exports(sdk_root: &Path) -> Result<()> {
    let path = sdk_root.join("src/index.ts");
    let content = fs::read_to_string(&path)?;
    let targets = wrapper_targets(sdk_root);

    let mut exports = Vec::new();
    let mut seen_classes = std::collections::HashSet::new();
    for target in targets {
        let spec_path = Path::new(DEFAULT_SPECS_DIR).join(format!("{}.json", target));
        let Ok(spec) = fs::read_to_string(&spec_path) else {
            continue;
        };
        let report: ApiReport = serde_json::from_str(&spec)?;
        if report.type_apis.is_empty() {
            continue;
        }
        let wrapper = to_ts_ident(&target);
        let classes = report
            .type_apis
            .iter()
            .map(|api| api.ts_name.clone())
            .filter(|name| seen_classes.insert(name.clone()))
            .collect::<Vec<_>>();
        if !classes.is_empty() {
            exports.push(format!(
                "export {{ {} }} from \"./wrappers/{}\";",
                classes.join(", "),
                wrapper
            ));
        }

        let dto_types = report
            .structs
            .iter()
            .filter(|item| item.dto_candidate && item.dto_enabled)
            .map(|item| {
                if item.name.ends_with("Dto") {
                    item.name.clone()
                } else {
                    format!("{}Dto", item.name)
                }
            })
            .collect::<Vec<_>>();
        if !dto_types.is_empty() {
            exports.push(format!(
                "export type {{ {} }} from \"./wrappers/{}\";",
                dto_types.join(", "),
                wrapper
            ));
        }
    }

    let body = if exports.is_empty() {
        "\n".to_string()
    } else {
        format!("\n{}\n", exports.join("\n"))
    };
    let updated = replace_generated_block(
        &content,
        GENERATED_TYPE_API_EXPORTS_BEGIN,
        GENERATED_TYPE_API_EXPORTS_END,
        &body,
    )?;
    fs::write(&path, updated)?;
    println!("Synchronized SDK Type API exports at {:?}", path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_generated_api_export_block_without_touching_static_exports() {
        let content = concat!(
            "// <inspector:generated-api-exports>\n",
            "// </inspector:generated-api-exports>\n",
            "export { LinalgApi } from \"./api/linalgApi\";\n"
        );
        let updated = replace_generated_block(
            content,
            GENERATED_SAFE_API_EXPORTS_BEGIN,
            GENERATED_SAFE_API_EXPORTS_END,
            "\nexport * as algebraicClasses from \"./api/algebraicApi\";\n",
        )
        .expect("markers are present");

        assert!(updated.contains("export * as algebraicClasses"));
        assert!(updated.contains("export { LinalgApi }"));
    }
}
