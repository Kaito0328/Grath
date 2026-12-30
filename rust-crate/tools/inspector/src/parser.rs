mod attributes;
mod boundary;
mod markers;
#[cfg(test)]
mod tests;
mod visitor;

use crate::codec::{CodecPlan, CodecRegistry, RustType};
use crate::types::*;
use anyhow::Result;
use attributes::{extract_doc_comments, extract_fn_info, has_serde_dto_derives};
use boundary::{annotate_codec_decisions, collect_unsupported_items};
use markers::{build_crate_apis, build_type_apis, extract_marker_api, MarkerApi};
use quote::ToTokens;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
// ★修正: ItemEnum を追加
use syn::{visit::Visit, Expr, ItemEnum, ItemFn, ItemImpl, ItemStruct};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
struct PendingCrateApi {
    crate_name: String,
    api_struct: String,
    api_crate_name: String,
}

#[derive(Debug, Clone)]
struct PendingTypeApi {
    crate_name: String,
    api_struct: String,
    target_type: RustType,
    ts_name: String,
}

struct ApiVisitor<'a> {
    report: ApiReport,
    current_impl_struct: Option<String>,
    current_crate: String,
    target_crate: String,
    config: &'a InspectorConfig,
    pending_crate_apis: Vec<PendingCrateApi>,
    pending_type_apis: Vec<PendingTypeApi>,
    pending_dto_types: Vec<String>,
}

impl<'a> ApiVisitor<'a> {
    fn new(target_crate: &str, config: &'a InspectorConfig) -> Self {
        Self {
            report: ApiReport::default(),
            current_impl_struct: None,
            current_crate: String::new(),
            target_crate: target_crate.to_string(),
            config,
            pending_crate_apis: Vec::new(),
            pending_type_apis: Vec::new(),
            pending_dto_types: Vec::new(),
        }
    }
    fn set_current_crate(&mut self, name: String) {
        self.current_crate = name;
    }
}
/// Read the public wire types independently of the domain crate's internal types.
pub(crate) fn wasm_dto_types(path: &Path) -> Result<Vec<StructInfo>> {
    let file = syn::parse_file(&fs::read_to_string(path)?)?;
    let config = InspectorConfig::default();
    let mut visitor = ApiVisitor::new("wasm", &config);
    visitor.set_current_crate("wasm".into());
    for item in &file.items {
        match item {
            syn::Item::Struct(item) => visitor.visit_item_struct(item),
            syn::Item::Enum(item) => visitor.visit_item_enum(item),
            _ => {}
        }
    }
    Ok(visitor.report.structs)
}

fn extract_crate_name(file_path: &Path, root_dir: &Path) -> String {
    let file_abs = fs::canonicalize(file_path).unwrap_or(file_path.to_path_buf());
    let root_abs = fs::canonicalize(root_dir).unwrap_or(root_dir.to_path_buf());

    if let Ok(relative) = file_abs.strip_prefix(&root_abs) {
        if let Some(first) = relative.components().next() {
            return first.as_os_str().to_string_lossy().to_string();
        }
    }
    "unknown".to_string()
}

/// 実装ブロックを解析対象から除外するか判定する
fn should_ignore_impl(struct_name: &str) -> bool {
    // "Error" で終わる構造体 (AppError, CommonErrorなど) の関数は収集しない
    if struct_name.ends_with("Error") || struct_name == "Polynomial" {
        return true;
    }
    false
}

pub fn run(
    source_dir: &str,
    output_path: &str,
    target_crate: &str,
    config: &InspectorConfig,
) -> Result<()> {
    let target_dir = Path::new(source_dir);
    let mut visitor = ApiVisitor::new(target_crate, config);

    // 再帰的にディレクトリを探索
    // Filesystem directory order is unspecified. Sorting prevents equivalent
    // source trees from producing different API specs and generated SDK files
    // on local machines and GitHub runners.
    for entry in WalkDir::new(target_dir)
        .sort_by_file_name()
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let crate_name = extract_crate_name(path, target_dir);

            // ここで対象クレートのファイルのみをパースする
            if crate_name == target_crate {
                visitor.set_current_crate(crate_name);
                let content = fs::read_to_string(path)?;
                if let Ok(ast) = syn::parse_file(&content) {
                    visitor.visit_file(&ast);
                }
            }
        }
    }

    // Dedupe structs/enums by name.
    // Multiple modules can legally define public items with the same ident, but our
    // downstream generators (TS, tests) assume unique exported names.
    let before_structs = visitor.report.structs.len();
    let mut seen_struct_names: HashSet<String> = HashSet::new();
    visitor
        .report
        .structs
        .retain(|s| seen_struct_names.insert(s.name.clone()));
    let after_structs = visitor.report.structs.len();
    if after_structs != before_structs {
        println!(
            "Deduped structs/enums by name for {}: {} -> {}",
            target_crate, before_structs, after_structs
        );
    }

    // 非公開構造体のフィルタリング
    let public_structs: HashSet<String> = visitor
        .report
        .structs
        .iter()
        .map(|s| s.name.clone())
        .collect();

    let before_count = visitor.report.impl_blocks.len();

    // ターゲット構造体が公開リストにあるものだけを残す
    visitor
        .report
        .impl_blocks
        .retain(|block| public_structs.contains(&block.target_struct));

    if config
        .marker_only_crates
        .iter()
        .any(|name| name == target_crate)
    {
        let marked: HashSet<_> = visitor
            .pending_crate_apis
            .iter()
            .map(|a| &a.api_struct)
            .chain(visitor.pending_type_apis.iter().map(|a| &a.api_struct))
            .collect();
        visitor
            .report
            .impl_blocks
            .retain(|b| marked.contains(&b.target_struct));
    }
    let after_count = visitor.report.impl_blocks.len();

    println!(
        "Filtered internal/ignored impl blocks: {} -> {}",
        before_count, after_count
    );

    visitor.report.crate_apis =
        build_crate_apis(&visitor.pending_crate_apis, &visitor.report.impl_blocks);
    visitor.report.type_apis =
        build_type_apis(&visitor.pending_type_apis, &visitor.report.impl_blocks);
    let dto_types: HashSet<String> = visitor.pending_dto_types.iter().cloned().collect();
    for item in &mut visitor.report.structs {
        item.dto_enabled = dto_types.contains(&item.name);
    }
    if !visitor.report.crate_apis.is_empty() || !visitor.report.type_apis.is_empty() {
        println!(
            "Detected marker APIs for {}: crate_apis={}, type_apis={}",
            target_crate,
            visitor.report.crate_apis.len(),
            visitor.report.type_apis.len()
        );
    }

    let registry = CodecRegistry::from_public_types(
        &visitor.report,
        public_structs.iter().cloned(),
        &config.known_boundary_types,
        &config.known_dto_types,
    );
    visitor.report.unsupported = collect_unsupported_items(&visitor.report, &registry);
    annotate_codec_decisions(&mut visitor.report, &registry);
    if !visitor.report.unsupported.is_empty() {
        println!(
            "Detected unsupported API boundary items for {}: {}",
            target_crate,
            visitor.report.unsupported.len()
        );
    }

    let json = serde_json::to_string_pretty(&visitor.report)?;
    fs::write(output_path, json)?;
    println!("Generated JSON at: {}", output_path);

    Ok(())
}
