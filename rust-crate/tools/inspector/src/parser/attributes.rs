use super::*;
pub(super) fn extract_doc_comments(attrs: &[syn::Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let syn::Meta::NameValue(nv) = &attr.meta {
                if let Expr::Lit(expr_lit) = &nv.value {
                    if let syn::Lit::Str(lit) = &expr_lit.lit {
                        lines.push(lit.value().trim().to_string());
                    }
                }
            }
        }
    }
    lines.join("\n")
}

/// A DTO must be serializable in both directions.  We intentionally inspect
/// derives rather than guessing from field shapes, since serde may be enabled
/// through custom attributes and the API author owns that contract.
pub(super) fn has_serde_dto_derives(attrs: &[syn::Attribute]) -> bool {
    let mut serialize = false;
    let mut deserialize = false;

    for attr in attrs {
        let _ = attr.parse_nested_meta(|meta| {
            // `#[derive(Serialize, Deserialize)]`
            if attr.path().is_ident("derive") {
                record_serde_derive(&meta.path, &mut serialize, &mut deserialize);
            }
            // `#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]`
            // is common in the existing crates.  Parse the nested derive list
            // as well so the spec reports capability accurately.
            if meta.path.is_ident("derive") {
                let _ = meta.parse_nested_meta(|derive| {
                    record_serde_derive(&derive.path, &mut serialize, &mut deserialize);
                    Ok(())
                });
            }
            Ok(())
        });

        // `syn::meta::ParseNestedMeta` deliberately treats `cfg_attr`'s
        // condition as opaque, so its nested `derive(...)` is not visited on
        // all syntactic forms. The token fallback is restricted to derive or
        // cfg_attr attributes and only recognizes the two serde trait names.
        if attr.path().is_ident("cfg_attr") {
            let tokens = attr.meta.to_token_stream().to_string();
            if tokens.contains("Serialize") {
                serialize = true;
            }
            if tokens.contains("Deserialize") {
                deserialize = true;
            }
        }
    }

    serialize && deserialize
}

fn record_serde_derive(path: &syn::Path, serialize: &mut bool, deserialize: &mut bool) {
    let Some(segment) = path.segments.last() else {
        return;
    };
    match segment.ident.to_string().as_str() {
        "Serialize" => *serialize = true,
        "Deserialize" => *deserialize = true,
        _ => {}
    }
}

/// `#[grath(dto)]` is the opt-in that changes a custom type's public boundary.
/// A serde-capable type without this marker remains compatible with the
/// existing Display/FromStr string facade.
pub(super) fn extract_fn_info(
    sig: &syn::Signature,
    attrs: &[syn::Attribute],
    vis: &syn::Visibility,
) -> FunctionInfo {
    let name = sig.ident.to_string();
    let doc = extract_doc_comments(attrs);

    let visibility = match vis {
        syn::Visibility::Public(_) => "pub".to_string(),
        syn::Visibility::Restricted(_) => "pub(...)".to_string(),
        syn::Visibility::Inherited => "private".to_string(),
    };

    let args: Vec<String> = sig
        .inputs
        .iter()
        .map(|arg| arg.to_token_stream().to_string())
        .collect();

    let typed_args = sig
        .inputs
        .iter()
        .map(|arg| match arg {
            syn::FnArg::Receiver(_) => FunctionArgInfo {
                name: "self".to_string(),
                rust_type: RustType::parse_str("Self"),
                is_receiver: true,
            },
            syn::FnArg::Typed(pat_type) => FunctionArgInfo {
                name: pat_type.pat.to_token_stream().to_string(),
                rust_type: RustType::from_syn_type(&pat_type.ty),
                is_receiver: false,
            },
        })
        .collect();

    let return_type = match &sig.output {
        syn::ReturnType::Default => "()".to_string(),
        syn::ReturnType::Type(_, ty) => ty.to_token_stream().to_string(),
    };
    let typed_return = match &sig.output {
        syn::ReturnType::Default => RustType::Unit,
        syn::ReturnType::Type(_, ty) => RustType::from_syn_type(ty),
    };

    FunctionInfo {
        name,
        visibility,
        args,
        return_type,
        doc,
        source_code: String::new(),
        typed_args,
        typed_return: Some(typed_return),
        codec_args: Vec::new(),
        codec_return: None,
    }
}
