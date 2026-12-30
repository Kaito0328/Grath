use super::*;
impl<'a, 'ast> Visit<'ast> for ApiVisitor<'a> {
    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        // 現在のファイルがターゲットクレートでなければスキップ
        if self.current_crate != self.target_crate {
            return;
        }
        if !matches!(node.vis, syn::Visibility::Public(_)) {
            return;
        }
        let name = node.ident.to_string();
        let doc = extract_doc_comments(&node.attrs);

        let fields = match &node.fields {
            syn::Fields::Named(f) => f
                .named
                .iter()
                .map(|field| {
                    let fname = field.ident.as_ref().unwrap().to_string();
                    let ftype = field.ty.to_token_stream().to_string();
                    format!("{}: {}", fname, ftype)
                })
                .collect(),
            syn::Fields::Unnamed(f) => f
                .unnamed
                .iter()
                .map(|field| field.ty.to_token_stream().to_string())
                .collect(),
            syn::Fields::Unit => Vec::new(),
        };

        self.report.structs.push(StructInfo {
            name,
            crate_name: self.current_crate.clone(),
            doc,
            fields,
            enum_variants: Vec::new(),
            dto_candidate: has_serde_dto_derives(&node.attrs),
            dto_enabled: false,
        });
        syn::visit::visit_item_struct(self, node);
    }

    // ★追加: Enum も StructInfo として登録する
    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        if self.current_crate != self.target_crate {
            return;
        }
        if !matches!(node.vis, syn::Visibility::Public(_)) {
            return;
        }

        let name = node.ident.to_string();
        let doc = extract_doc_comments(&node.attrs);

        // Keep legacy display strings, plus structured fields for strict DTO
        // TypeScript enum definitions.
        let fields = node
            .variants
            .iter()
            .map(|v| {
                let v_name = v.ident.to_string();
                match &v.fields {
                    syn::Fields::Unit => v_name,
                    syn::Fields::Unnamed(f) => {
                        let types: Vec<_> = f
                            .unnamed
                            .iter()
                            .map(|field| field.ty.to_token_stream().to_string())
                            .collect();
                        format!("{}({})", v_name, types.join(", "))
                    }
                    syn::Fields::Named(_) => format!("{} {{...}}", v_name),
                }
            })
            .collect();
        let enum_variants = node
            .variants
            .iter()
            .map(|variant| {
                let fields = match &variant.fields {
                    syn::Fields::Unit => EnumVariantFields::Unit,
                    syn::Fields::Unnamed(fields) => EnumVariantFields::Unnamed(
                        fields
                            .unnamed
                            .iter()
                            .map(|field| RustType::from_syn_type(&field.ty))
                            .collect(),
                    ),
                    syn::Fields::Named(fields) => EnumVariantFields::Named(
                        fields
                            .named
                            .iter()
                            .filter_map(|field| {
                                field.ident.as_ref().map(|ident| FunctionArgInfo {
                                    name: ident.to_string(),
                                    rust_type: RustType::from_syn_type(&field.ty),
                                    is_receiver: false,
                                })
                            })
                            .collect(),
                    ),
                };
                EnumVariantInfo {
                    name: variant.ident.to_string(),
                    fields,
                }
            })
            .collect();

        self.report.structs.push(StructInfo {
            name,
            crate_name: self.current_crate.clone(),
            doc,
            fields,
            enum_variants,
            dto_candidate: has_serde_dto_derives(&node.attrs),
            dto_enabled: false,
        });

        syn::visit::visit_item_enum(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        // 設定ファイルの無視リストを使用
        if self.config.ignored_crates.contains(&self.current_crate) {
            return;
        }

        if self.current_crate != self.target_crate {
            return;
        }

        let target_name = node.self_ty.to_token_stream().to_string();

        if let Some(marker) = extract_marker_api(node, &self.current_crate, &target_name) {
            match marker {
                MarkerApi::Crate(api) => self.pending_crate_apis.push(api),
                MarkerApi::Type(api) => self.pending_type_apis.push(api),
                MarkerApi::Dto(type_name) => self.pending_dto_types.push(type_name),
            }
            return;
        }

        // Error型などは関数を収集せずスキップする
        if should_ignore_impl(&target_name) {
            return;
        }

        let prev_impl = self.current_impl_struct.clone();
        self.current_impl_struct = Some(target_name.clone());

        let mut block_info = ImplBlockInfo {
            crate_name: self.current_crate.clone(),
            target_struct: target_name,
            functions: Vec::new(),
        };

        for item in &node.items {
            if let syn::ImplItem::Fn(method) = item {
                if !matches!(method.vis, syn::Visibility::Public(_)) {
                    continue;
                }
                let source_code = method.to_token_stream().to_string();
                let mut fn_info = extract_fn_info(&method.sig, &method.attrs, &method.vis);
                fn_info.source_code = source_code;
                block_info.functions.push(fn_info);
            }
        }

        self.report.impl_blocks.push(block_info);
        self.current_impl_struct = prev_impl;
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        syn::visit::visit_item_fn(self, node);
    }
}

// --- ヘルパー関数 ---
