mod collections;
mod plans;
#[cfg(test)]
mod tests;
use super::type_model::{RustPrimitive, RustType};
use plans::{dto_supported, primitive_ts_input, primitive_ts_output, supported, unsupported};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoundaryKind {
    Unit,
    Primitive,
    BigIntPrimitive,
    String,
    TypedArray,
    PrimitiveArray,
    StringBoundary,
    Dto,
    Option(Box<BoundaryKind>),
    Result(Box<BoundaryKind>),
}

/// The external representation selected by the registry.  Keeping this
/// separate from `BoundaryKind` makes the migration path explicit: existing
/// custom types retain `String`, while a future DTO codec can use `Dto`
/// without generators inferring a transport from a type spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryMode {
    Native,
    String,
    Dto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryCodec {
    pub rust_type: RustType,
    pub ts_input_type: String,
    pub ts_output_type: String,
    pub wasm_arg_type: String,
    pub wasm_return_type: String,
    pub kind: BoundaryKind,
    pub mode: BoundaryMode,
    pub uses_fallible_decode: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsupportedReason {
    pub rust_type: RustType,
    pub reason: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CodecPlan {
    Supported(BoundaryCodec),
    Unsupported(UnsupportedReason),
}

impl CodecPlan {
    pub fn is_supported(&self) -> bool {
        matches!(self, Self::Supported(_))
    }

    pub fn unsupported_reason(&self) -> Option<&str> {
        match self {
            Self::Unsupported(reason) => Some(&reason.reason),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CodecRegistry {
    custom_types: HashSet<String>,
    dto_types: HashSet<String>,
}

impl CodecRegistry {
    pub fn new<I, S>(custom_types: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            custom_types: custom_types.into_iter().map(Into::into).collect(),
            dto_types: HashSet::new(),
        }
    }

    pub fn with_custom_types(custom_types: &[String]) -> Self {
        Self::new(custom_types.iter().cloned())
    }

    /// Register explicit DTO boundary types. They take precedence over the
    /// compatible string boundary for the same name.
    pub fn with_dto_types<I, S, J, T>(custom_types: I, dto_types: J) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
        J: IntoIterator<Item = T>,
        T: Into<String>,
    {
        Self {
            custom_types: custom_types.into_iter().map(Into::into).collect(),
            dto_types: dto_types.into_iter().map(Into::into).collect(),
        }
    }

    pub fn classify_arg(&self, ty: &RustType) -> CodecPlan {
        self.classify(ty, CodecPosition::Arg)
    }

    pub fn classify_return(&self, ty: &RustType) -> CodecPlan {
        self.classify(ty, CodecPosition::Return)
    }

    fn classify(&self, ty: &RustType, position: CodecPosition) -> CodecPlan {
        match ty {
            RustType::Reference { inner, .. } => self.classify(inner, position),
            RustType::Result { ok, .. } if position == CodecPosition::Arg => unsupported(
                ty,
                "Result values are return-only boundaries; accept the Ok payload or a DTO instead",
            ),
            RustType::Result { ok, .. } => match self.classify(ok, position) {
                CodecPlan::Supported(mut codec) => {
                    codec.rust_type = ty.clone();
                    codec.kind = BoundaryKind::Result(Box::new(codec.kind));
                    CodecPlan::Supported(codec)
                }
                CodecPlan::Unsupported(reason) => CodecPlan::Unsupported(UnsupportedReason {
                    rust_type: ty.clone(),
                    reason: format!("unsupported Result ok type: {}", reason.reason),
                    recommendation: reason.recommendation,
                }),
            },
            RustType::Option(inner) => match self.classify(inner, position) {
                CodecPlan::Supported(mut codec) => {
                    codec.rust_type = ty.clone();
                    codec.ts_input_type = format!("{} | null", codec.ts_input_type);
                    codec.ts_output_type = format!("{} | null", codec.ts_output_type);
                    // DTOs cross wasm-bindgen as one JsValue; serde handles
                    // null ↔ Option<T> inside that value. Wrapping it in
                    // Option<JsValue> would make the generated function
                    // return type disagree with serde_wasm_bindgen::to_value.
                    if !matches!(codec.mode, BoundaryMode::Dto) {
                        codec.wasm_arg_type = format!("Option<{}>", codec.wasm_arg_type);
                        codec.wasm_return_type = format!("Option<{}>", codec.wasm_return_type);
                    }
                    codec.kind = BoundaryKind::Option(Box::new(codec.kind));
                    CodecPlan::Supported(codec)
                }
                CodecPlan::Unsupported(reason) => CodecPlan::Unsupported(UnsupportedReason {
                    rust_type: ty.clone(),
                    reason: format!("unsupported Option inner type: {}", reason.reason),
                    recommendation: reason.recommendation,
                }),
            },
            RustType::Unit => supported(ty, "void", "void", "()", "()", BoundaryKind::Unit, false),
            RustType::String | RustType::Str => supported(
                ty,
                "string",
                "string",
                if matches!(ty, RustType::Str) && position == CodecPosition::Arg {
                    "&str"
                } else {
                    "String"
                },
                "String",
                BoundaryKind::String,
                false,
            ),
            RustType::Primitive(primitive) => self.classify_primitive(ty, primitive),
            RustType::Vec(inner) => self.classify_vec(ty, inner, position),
            RustType::Path(path) if matches!(path.last_segment(), Some("HashMap" | "BTreeMap")) => {
                self.classify_string_key_map(ty, path)
            }
            RustType::Path(_) => self.classify_custom_type(ty),
            RustType::Tuple(items) => {
                if items.is_empty() {
                    supported(ty, "void", "void", "()", "()", BoundaryKind::Unit, false)
                } else if items.iter().all(|item| self.is_serde_dto_capable(item)) {
                    dto_supported(ty, "unknown", "unknown")
                } else {
                    unsupported(ty, "tuple contains a non-DTO custom type; mark it GrathDto or expose a string facade")
                }
            }
            RustType::Slice(_) => unsupported(ty, "slice boundaries are not supported; use Vec<T>"),
            RustType::Array { inner, .. } => {
                if self.is_serde_dto_capable(inner) {
                    dto_supported(ty, "unknown[]", "unknown[]")
                } else {
                    unsupported(ty, "array contains a non-DTO custom type; use Vec<T> or mark the element GrathDto")
                }
            }
            RustType::Unknown(raw) => unsupported(ty, &format!("unknown Rust type syntax: {raw}")),
        }
    }

    fn classify_primitive(&self, ty: &RustType, primitive: &RustPrimitive) -> CodecPlan {
        if primitive.is_bigint_boundary() {
            return supported(
                ty,
                "number | bigint",
                "bigint",
                primitive.as_rust(),
                primitive.as_rust(),
                BoundaryKind::BigIntPrimitive,
                false,
            );
        }

        let ts = if matches!(primitive, RustPrimitive::Bool) {
            "boolean"
        } else {
            "number"
        };
        supported(
            ty,
            ts,
            ts,
            primitive.as_rust(),
            primitive.as_rust(),
            BoundaryKind::Primitive,
            false,
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodecPosition {
    Arg,
    Return,
}
