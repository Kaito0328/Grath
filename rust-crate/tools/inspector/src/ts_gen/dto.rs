use super::mapping::dto_ts_type;
use super::*;
/// DTO Rust names conventionally end in `Dto`.  Avoid exposing an awkward
/// `FooDtoDto` type while retaining the established `Foo` -> `FooDto` rule.
pub(crate) fn dto_ts_name(name: &str) -> String {
    if name.ends_with("Dto") {
        name.to_string()
    } else {
        format!("{}Dto", name)
    }
}

fn rust_type_to_ts(ty: &str, known_structs: &HashSet<String>) -> String {
    let mut t = ty.trim().replace(" ", "");
    if t.starts_with("&mut") {
        t = t[4..].to_string();
    } else if t.starts_with("&") {
        t = t[1..].to_string();
    }

    if t == "()" {
        return "void".to_string();
    }
    if t == "bool" {
        return "boolean".to_string();
    }
    if t == "String" || t == "str" || t == "char" {
        return "string".to_string();
    }
    if t.starts_with("Result<") {
        return rust_type_to_ts(&t[7..t.len() - 1], known_structs);
    }
    if t.starts_with("Option<") {
        return format!(
            "{} | null",
            rust_type_to_ts(&t[7..t.len() - 1], known_structs)
        );
    }
    if t.starts_with("Vec<") {
        return super::mapping::array_type(rust_type_to_ts(&t[4..t.len() - 1], known_structs));
    }
    if t.starts_with("Box<") {
        return rust_type_to_ts(&t[4..t.len() - 1], known_structs);
    }

    if t == "i64" || t == "u64" || t == "i128" || t == "u128" || t == "usize" || t == "isize" {
        return "number | string".to_string();
    }
    if t == "f32"
        || t == "f64"
        || t == "i32"
        || t == "u32"
        || t == "i16"
        || t == "u16"
        || t == "i8"
        || t == "u8"
    {
        return "number".to_string();
    }

    if known_structs.contains(&t) {
        return dto_ts_name(&t);
    }
    if t == "Self" {
        return "any".to_string();
    }
    "unknown".to_string()
}

pub(super) fn generate_ts_type_def(s: &StructInfo, known_structs: &HashSet<String>) -> String {
    let ts_name = dto_ts_name(&s.name);
    if !s.enum_variants.is_empty() {
        let mut out = format!("export type {} =\n", ts_name);
        for variant in &s.enum_variants {
            match &variant.fields {
                EnumVariantFields::Unit => {
                    out.push_str(&format!("  | {{ kind: \"{}\" }}\n", variant.name));
                }
                EnumVariantFields::Unnamed(items) if items.len() == 1 => {
                    out.push_str(&format!(
                        "  | {{ kind: \"{}\"; value: {} }}\n",
                        variant.name,
                        dto_ts_type(&items[0])
                    ));
                }
                EnumVariantFields::Unnamed(items) => {
                    out.push_str(&format!(
                        "  | {{ kind: \"{}\"; value: [{}] }}\n",
                        variant.name,
                        items.iter().map(dto_ts_type).collect::<Vec<_>>().join(", ")
                    ));
                }
                EnumVariantFields::Named(fields) => {
                    out.push_str(&format!("  | {{ kind: \"{}\";", variant.name));
                    for field in fields {
                        out.push_str(&format!(
                            " {}: {};",
                            field.name,
                            dto_ts_type(&field.rust_type)
                        ));
                    }
                    out.push_str(" }\n");
                }
            }
        }
        out.push_str(";\n");
        return out;
    }
    let is_enum = s
        .fields
        .iter()
        .any(|f| !f.contains(":") || f.contains("(") || f.contains("{"));

    let mut out = format!("export type {} =\n", ts_name);

    if is_enum {
        for (i, f) in s.fields.iter().enumerate() {
            let prefix = if i == 0 { "  | " } else { "  | " };

            if f.contains("(") {
                let parts: Vec<&str> = f.splitn(2, '(').collect();
                let kind = parts[0].trim();
                let inner = parts[1].trim_end_matches(')').trim();
                let mapped = rust_type_to_ts(inner, known_structs);
                out.push_str(&format!(
                    "{prefix}{{ kind: \"{}\"; value: {} }}\n",
                    kind, mapped
                ));
            } else if f.contains("{") {
                out.push_str(&format!(
                    "{prefix}{{ kind: \"{}\"; value: Record<string, unknown> }}\n",
                    f.split('{').next().unwrap().trim()
                ));
            } else {
                out.push_str(&format!("{prefix}{{ kind: \"{}\" }}\n", f.trim()));
            }
        }
        out.push_str(";\n");
    } else {
        out.push_str("  {\n");
        for f in &s.fields {
            let parts: Vec<&str> = f.splitn(2, ':').collect();
            if parts.len() == 2 {
                let fname = parts[0].trim();
                let ftype = parts[1].trim();
                let ts_type = rust_type_to_ts(ftype, known_structs);
                out.push_str(&format!("    {}: {};\n", fname, ts_type));
            }
        }
        out.push_str("  };\n");
    }
    out
}

pub(super) fn generate_enabled_dto_type_defs(report: &ApiReport) -> String {
    let dto_names: HashSet<String> = report
        .structs
        .iter()
        .filter(|item| item.dto_candidate && item.dto_enabled)
        .map(|item| item.name.clone())
        .collect();
    report
        .structs
        .iter()
        .filter(|item| item.dto_candidate && item.dto_enabled)
        .map(|item| generate_ts_type_def(item, &dto_names))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn array_element_unions_preserve_nesting() {
    let types = HashSet::new();
    assert_eq!(
        rust_type_to_ts("Vec<Vec<u64>>", &types),
        "Array<Array<number | string>>"
    );
    assert_eq!(
        rust_type_to_ts("Vec<Option<f64>>", &types),
        "Array<number | null>"
    );
    assert_eq!(rust_type_to_ts("Vec<Vec<f64>>", &types), "number[][]");
}
