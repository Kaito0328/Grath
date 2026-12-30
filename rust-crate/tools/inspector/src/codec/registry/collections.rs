use super::*;
impl CodecRegistry {
    pub(super) fn classify_vec(
        &self,
        ty: &RustType,
        inner: &RustType,
        _position: CodecPosition,
    ) -> CodecPlan {
        match inner.without_reference() {
            RustType::Primitive(RustPrimitive::F64) => supported(
                ty,
                "Float64Array | number[]",
                "Float64Array",
                "Vec<f64>",
                "Vec<f64>",
                BoundaryKind::TypedArray,
                false,
            ),
            RustType::Primitive(RustPrimitive::F32) => supported(
                ty,
                "Float32Array | number[]",
                "Float32Array",
                "Vec<f32>",
                "Vec<f32>",
                BoundaryKind::TypedArray,
                false,
            ),
            RustType::Primitive(RustPrimitive::U8) => supported(
                ty,
                "Uint8Array | number[]",
                "Uint8Array",
                "Vec<u8>",
                "Vec<u8>",
                BoundaryKind::TypedArray,
                false,
            ),
            RustType::Primitive(p) => supported(
                ty,
                &format!("{}[]", primitive_ts_input(p)),
                &format!("{}[]", primitive_ts_output(p)),
                &format!("Vec<{}>", p.as_rust()),
                &format!("Vec<{}>", p.as_rust()),
                BoundaryKind::PrimitiveArray,
                false,
            ),
            RustType::String | RustType::Str => supported(
                ty,
                "string[]",
                "string[]",
                "Vec<String>",
                "Vec<String>",
                BoundaryKind::PrimitiveArray,
                false,
            ),
            RustType::Path(_) if self.is_dto_supported(inner) => supported(
                ty,
                "unknown[]",
                "unknown[]",
                "JsValue",
                "JsValue",
                BoundaryKind::Dto,
                true,
            ),
            RustType::Path(_) if self.is_custom_supported(inner) => unsupported(
                ty,
                "Vec<custom type> boundaries are not supported yet; expose a dedicated string or DTO API instead",
            ),
            _ => unsupported(
                ty,
                &format!("Vec inner type is not supported: {}", inner.canonical()),
            ),
        }
    }

    pub(super) fn classify_custom_type(&self, ty: &RustType) -> CodecPlan {
        if self.is_dto_supported(ty) {
            return supported(
                ty,
                "unknown",
                "unknown",
                "JsValue",
                "JsValue",
                BoundaryKind::Dto,
                true,
            );
        }
        if self.is_custom_supported(ty) {
            supported(
                ty,
                "string",
                "string",
                "&str",
                "String",
                BoundaryKind::StringBoundary,
                true,
            )
        } else {
            unsupported(
                ty,
                &format!(
                    "custom type is not registered for string boundary: {}",
                    ty.canonical()
                ),
            )
        }
    }

    pub(super) fn classify_string_key_map(
        &self,
        ty: &RustType,
        path: &crate::codec::RustPathType,
    ) -> CodecPlan {
        let Some(key) = path.args.first() else {
            return unsupported(ty, "map requires key and value type parameters");
        };
        let Some(value) = path.args.get(1) else {
            return unsupported(ty, "map requires key and value type parameters");
        };
        if !matches!(key.without_reference(), RustType::String | RustType::Str) {
            return unsupported(ty, "map DTO boundary requires String keys; use Vec<{ key, value }> for other key types");
        }
        if !self.is_serde_dto_capable(value) {
            return unsupported(ty, "map value is not DTO-capable; mark the custom value type GrathDto or use a string facade");
        }
        dto_supported(ty, "Record<string, unknown>", "Record<string, unknown>")
    }

    /// Determines whether serde can safely own a composite boundary. Native
    /// scalars and explicit DTOs qualify; legacy Display/FromStr values do not.
    pub(super) fn is_serde_dto_capable(&self, ty: &RustType) -> bool {
        match ty.without_reference() {
            RustType::Unit | RustType::String | RustType::Str | RustType::Primitive(_) => true,
            RustType::Path(path) if matches!(path.last_segment(), Some("HashMap" | "BTreeMap")) => {
                matches!(
                    self.classify_string_key_map(ty.without_reference(), path),
                    CodecPlan::Supported(_)
                )
            }
            RustType::Path(_) => self.is_dto_supported(ty),
            RustType::Vec(inner)
            | RustType::Slice(inner)
            | RustType::Option(inner)
            | RustType::Array { inner, .. } => self.is_serde_dto_capable(inner),
            RustType::Tuple(items) => items.iter().all(|item| self.is_serde_dto_capable(item)),
            RustType::Result { ok, .. } => self.is_serde_dto_capable(ok),
            RustType::Reference { inner, .. } => self.is_serde_dto_capable(inner),
            RustType::Unknown(_) => false,
        }
    }

    pub(super) fn is_custom_supported(&self, ty: &RustType) -> bool {
        let Some(base) = ty.without_reference().base_ident() else {
            return false;
        };
        base == "Self" || self.custom_types.contains(base)
    }

    pub(super) fn is_dto_supported(&self, ty: &RustType) -> bool {
        ty.without_reference()
            .base_ident()
            .is_some_and(|base| self.dto_types.contains(base))
    }
}
