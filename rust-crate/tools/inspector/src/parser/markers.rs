use super::*;
pub(super) enum MarkerApi {
    Crate(PendingCrateApi),
    Type(PendingTypeApi),
    Dto(String),
}

pub(super) fn extract_marker_api(
    node: &ItemImpl,
    crate_name: &str,
    target_name: &str,
) -> Option<MarkerApi> {
    let (_, trait_path, _) = node.trait_.as_ref()?;
    let trait_name = trait_path.segments.last()?.ident.to_string();
    let api_struct = compact_type_string(target_name);

    match trait_name.as_str() {
        "GrathCrateApi" => {
            let api_crate_name = extract_assoc_const_string(node, "CRATE_NAME")
                .unwrap_or_else(|| crate_name.to_string());
            Some(MarkerApi::Crate(PendingCrateApi {
                crate_name: crate_name.to_string(),
                api_struct,
                api_crate_name,
            }))
        }
        "GrathTypeApi" => {
            let target_type = extract_assoc_type(node, "Target")?;
            let ts_name = extract_assoc_const_string(node, "TS_NAME")
                .or_else(|| target_type.base_ident().map(str::to_string))
                .unwrap_or_else(|| api_struct.trim_end_matches("Api").to_string());
            Some(MarkerApi::Type(PendingTypeApi {
                crate_name: crate_name.to_string(),
                api_struct,
                target_type,
                ts_name,
            }))
        }
        "GrathDto" => Some(MarkerApi::Dto(api_struct)),
        _ => None,
    }
}

fn extract_assoc_type(node: &ItemImpl, name: &str) -> Option<RustType> {
    node.items.iter().find_map(|item| {
        let syn::ImplItem::Type(item_type) = item else {
            return None;
        };
        if item_type.ident == name {
            Some(RustType::from_syn_type(&item_type.ty))
        } else {
            None
        }
    })
}

fn extract_assoc_const_string(node: &ItemImpl, name: &str) -> Option<String> {
    node.items.iter().find_map(|item| {
        let syn::ImplItem::Const(item_const) = item else {
            return None;
        };
        if item_const.ident != name {
            return None;
        }
        extract_string_literal(&item_const.expr)
    })
}

fn extract_string_literal(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Lit(expr_lit) => match &expr_lit.lit {
            syn::Lit::Str(lit) => Some(lit.value()),
            _ => None,
        },
        syn::Expr::Group(group) => extract_string_literal(&group.expr),
        syn::Expr::Paren(paren) => extract_string_literal(&paren.expr),
        _ => None,
    }
}

fn compact_type_string(value: &str) -> String {
    value.replace(' ', "")
}

pub(super) fn build_crate_apis(
    pending: &[PendingCrateApi],
    impl_blocks: &[ImplBlockInfo],
) -> Vec<CrateApiInfo> {
    let functions_by_struct = functions_by_struct(impl_blocks);
    pending
        .iter()
        .map(|api| CrateApiInfo {
            crate_name: api.crate_name.clone(),
            api_struct: api.api_struct.clone(),
            api_crate_name: api.api_crate_name.clone(),
            functions: functions_by_struct
                .get(&api.api_struct)
                .cloned()
                .unwrap_or_default(),
        })
        .collect()
}

pub(super) fn build_type_apis(
    pending: &[PendingTypeApi],
    impl_blocks: &[ImplBlockInfo],
) -> Vec<TypeApiInfo> {
    let functions_by_struct = functions_by_struct(impl_blocks);
    pending
        .iter()
        .map(|api| TypeApiInfo {
            crate_name: api.crate_name.clone(),
            api_struct: api.api_struct.clone(),
            target_type: api.target_type.clone(),
            ts_name: api.ts_name.clone(),
            functions: functions_by_struct
                .get(&api.api_struct)
                .cloned()
                .unwrap_or_default(),
        })
        .collect()
}

pub(super) fn functions_by_struct(
    impl_blocks: &[ImplBlockInfo],
) -> HashMap<String, Vec<FunctionInfo>> {
    let mut out: HashMap<String, Vec<FunctionInfo>> = HashMap::new();
    for block in impl_blocks {
        out.entry(block.target_struct.clone())
            .or_default()
            .extend(block.functions.clone());
    }
    out
}
