use super::*;
use crate::types::{ApiReport, FunctionArgInfo, FunctionInfo, ImplBlockInfo, TypeApiInfo};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn escape_ts_literal_escapes_backslash_and_quote() {
    assert_eq!(escape_ts_literal("G=1\r\nH=2\t"), r"G=1\r\nH=2\t");
    assert_eq!(escape_ts_literal("\""), "\\\"");
    assert_eq!(escape_ts_literal("\\"), "\\\\");
    assert_eq!(
        escape_ts_literal("{\"k\":\"a\\\\b\"}"),
        "{\\\"k\\\":\\\"a\\\\\\\\b\\\"}"
    );
}

#[test]
fn generate_ts_test_escapes_expected_json_string() {
    let report = ApiReport {
        structs: vec![],
        impl_blocks: vec![ImplBlockInfo {
            crate_name: "statistics".to_string(),
            target_struct: "StatisticsApi".to_string(),
            functions: vec![FunctionInfo {
                name: "get_descriptive_stats".to_string(),
                visibility: "pub".to_string(),
                args: vec!["csv: String".to_string()],
                return_type: "Result<String>".to_string(),
                doc: String::new(),
                source_code: String::new(),
                typed_args: vec![],
                typed_return: None,
                codec_args: vec![],
                codec_return: None,
            }],
        }],
        crate_apis: vec![],
        type_apis: vec![],
        unsupported: vec![],
    };

    let uniq = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    let tmp_dir = std::env::temp_dir().join(format!("inspector-ts-test-{}", uniq));
    fs::create_dir_all(&tmp_dir).expect("mkdir");
    let yaml_path = tmp_dir.join("statistics.yml");
    let out_path = tmp_dir.join("statistics.test.ts");

    let yaml = r#"
- function: StatisticsApi::get_descriptive_stats
  inputs:
    - "1,2,3"
  expected: '{"mean":2.0,"note":"a\\b"}'
"#;

    fs::write(&yaml_path, yaml).expect("write yaml");
    generate_ts_test(
        &report,
        yaml_path.to_str().expect("yaml str"),
        out_path.to_str().expect("out str"),
        "statistics",
    )
    .expect("generate");

    let generated = fs::read_to_string(&out_path).expect("read out");
    assert!(generated.contains("expect(normalizeJsonNumbers(JSON.parse(String(result)))).toEqual(normalizeJsonNumbers(JSON.parse(\"{\\\"mean\\\":2.0,\\\"note\\\":\\\"a\\\\\\\\b\\\"}\")));"));

    let _ = fs::remove_file(&yaml_path);
    let _ = fs::remove_file(&out_path);
    let _ = fs::remove_dir(&tmp_dir);
}

#[test]
fn type_api_tests_use_structured_argument_types() {
    let report = ApiReport {
        structs: vec![],
        impl_blocks: vec![],
        crate_apis: vec![],
        type_apis: vec![TypeApiInfo {
            crate_name: "linalg".to_string(),
            api_struct: "RationalMatrixApi".to_string(),
            target_type: RustType::parse_str("Matrix<Rational>"),
            ts_name: "RationalMatrix".to_string(),
            functions: vec![FunctionInfo {
                name: "zeros".to_string(),
                visibility: "pub".to_string(),
                // Deliberately stale legacy values: Type API rendering must
                // use the structured `usize` metadata below.
                args: vec!["rows: String".to_string(), "cols: String".to_string()],
                return_type: "String".to_string(),
                doc: String::new(),
                source_code: String::new(),
                typed_args: vec![
                    FunctionArgInfo {
                        name: "rows".to_string(),
                        rust_type: RustType::parse_str("usize"),
                        is_receiver: false,
                    },
                    FunctionArgInfo {
                        name: "cols".to_string(),
                        rust_type: RustType::parse_str("usize"),
                        is_receiver: false,
                    },
                ],
                typed_return: Some(RustType::parse_str("Matrix<Rational>")),
                codec_args: vec![],
                codec_return: None,
            }],
        }],
        unsupported: vec![],
    };

    let uniq = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    let tmp_dir = std::env::temp_dir().join(format!("inspector-type-api-test-{}", uniq));
    fs::create_dir_all(&tmp_dir).expect("mkdir");
    let yaml_path = tmp_dir.join("linalg.yml");
    let out_path = tmp_dir.join("linalg.test.ts");
    fs::write(
        &yaml_path,
        "- function: RationalMatrixApi::zeros\n  inputs: [\"2\", \"3\"]\n  expected: 0,0,0;0,0,0\n",
    )
    .expect("write yaml");

    generate_ts_test(
        &report,
        yaml_path.to_str().expect("yaml str"),
        out_path.to_str().expect("out str"),
        "linalg",
    )
    .expect("generate");

    let generated = fs::read_to_string(&out_path).expect("read generated");
    assert!(generated.contains("const arg0 = 2;"));
    assert!(generated.contains("const arg1 = 3;"));
    assert!(generated.contains("RationalMatrix.zeros(arg0, arg1)"));
    assert!(!generated.contains("const arg0 = \"2\";"));

    let _ = fs::remove_file(&yaml_path);
    let _ = fs::remove_file(&out_path);
    let _ = fs::remove_dir(&tmp_dir);
}
