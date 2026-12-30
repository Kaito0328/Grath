use super::*;
use syn::parse_quote;

#[test]
fn extracts_type_api_marker() {
    let item: ItemImpl = parse_quote! {
        impl GrathTypeApi for MatrixApi {
            type Target = Matrix<Rational>;
            const TS_NAME: &'static str = "RationalMatrix";
        }
    };

    let marker = extract_marker_api(&item, "linalg", "MatrixApi").expect("marker");
    let MarkerApi::Type(api) = marker else {
        panic!("expected type api");
    };

    assert_eq!(api.crate_name, "linalg");
    assert_eq!(api.api_struct, "MatrixApi");
    assert_eq!(api.target_type.canonical(), "Matrix<Rational>");
    assert_eq!(api.ts_name, "RationalMatrix");
}

#[test]
fn recognizes_serde_derives_inside_cfg_attr() {
    let item: ItemStruct = parse_quote! {
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub struct Point { pub x: f64 }
    };
    assert!(has_serde_dto_derives(&item.attrs));
}

#[test]
fn extracts_crate_api_marker() {
    let item: ItemImpl = parse_quote! {
        impl common::prelude::GrathCrateApi for LinalgApi {
            const CRATE_NAME: &'static str = "linalg";
        }
    };

    let marker = extract_marker_api(&item, "linalg", "LinalgApi").expect("marker");
    let MarkerApi::Crate(api) = marker else {
        panic!("expected crate api");
    };

    assert_eq!(api.crate_name, "linalg");
    assert_eq!(api.api_struct, "LinalgApi");
    assert_eq!(api.api_crate_name, "linalg");
}

#[test]
fn links_marker_api_to_inherent_impl_functions() {
    let pending = vec![PendingTypeApi {
        crate_name: "linalg".to_string(),
        api_struct: "MatrixApi".to_string(),
        target_type: RustType::parse_str("Matrix<Rational>"),
        ts_name: "RationalMatrix".to_string(),
    }];
    let impl_blocks = vec![ImplBlockInfo {
        crate_name: "linalg".to_string(),
        target_struct: "MatrixApi".to_string(),
        functions: vec![FunctionInfo {
            name: "inverse".to_string(),
            visibility: "pub".to_string(),
            args: vec!["a: Matrix < Rational >".to_string()],
            return_type: "Result < Matrix < Rational >, LinalgError >".to_string(),
            doc: String::new(),
            source_code: String::new(),
            typed_args: vec![],
            typed_return: None,
            codec_args: vec![],
            codec_return: None,
        }],
    }];

    let type_apis = build_type_apis(&pending, &impl_blocks);
    assert_eq!(type_apis.len(), 1);
    assert_eq!(type_apis[0].functions.len(), 1);
    assert_eq!(type_apis[0].functions[0].name, "inverse");
}

#[test]
fn records_unsupported_custom_vector_boundary_in_spec() {
    let report = ApiReport {
        structs: vec![],
        impl_blocks: vec![ImplBlockInfo {
            crate_name: "linalg".to_string(),
            target_struct: "MatrixApi".to_string(),
            functions: vec![FunctionInfo {
                name: "combine".to_string(),
                visibility: "pub".to_string(),
                args: vec!["items: Vec<Matrix<Rational>>".to_string()],
                return_type: "()".to_string(),
                doc: String::new(),
                source_code: String::new(),
                typed_args: vec![FunctionArgInfo {
                    name: "items".to_string(),
                    rust_type: RustType::parse_str("Vec<Matrix<Rational>>"),
                    is_receiver: false,
                }],
                typed_return: Some(RustType::Unit),
                codec_args: vec![],
                codec_return: None,
            }],
        }],
        crate_apis: vec![],
        type_apis: vec![TypeApiInfo {
            crate_name: "linalg".to_string(),
            api_struct: "MatrixApi".to_string(),
            target_type: RustType::parse_str("Matrix<Rational>"),
            ts_name: "RationalMatrix".to_string(),
            functions: vec![],
        }],
        unsupported: vec![],
    };
    let registry = CodecRegistry::for_report(&report, &[], &[]);

    let unsupported = collect_unsupported_items(&report, &registry);
    assert_eq!(unsupported.len(), 1);
    assert_eq!(unsupported[0].position, "arg:items");
    assert!(unsupported[0].reason.contains("Vec<custom type>"));
}
