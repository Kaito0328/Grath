use super::CodecRegistry;
use crate::types::ApiReport;

impl CodecRegistry {
    /// Type API の対象には他 crate で定義されたジェネリック型も含まれる。
    pub(crate) fn for_report(report: &ApiReport, known: &[String], dtos: &[String]) -> Self {
        Self::from_public_types(
            report,
            report.structs.iter().map(|s| s.name.clone()),
            known,
            dtos,
        )
    }

    pub(crate) fn from_public_types(
        report: &ApiReport,
        public_types: impl Iterator<Item = String>,
        known: &[String],
        dtos: &[String],
    ) -> Self {
        let types = public_types.chain(known.iter().cloned()).chain(
            report
                .type_apis
                .iter()
                .filter_map(|api| api.target_type.base_ident().map(str::to_owned)),
        );
        let dto_types = report
            .structs
            .iter()
            .filter(|item| item.dto_candidate && item.dto_enabled)
            .map(|item| item.name.clone())
            .chain(dtos.iter().cloned());
        Self::with_dto_types(types, dto_types)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::{BoundaryMode, CodecPlan, RustType};

    #[test]
    fn distinguishes_explicit_dtos_from_candidates_and_external_types() {
        let report:ApiReport=serde_json::from_value(serde_json::json!({
            "impl_blocks": [],
            "structs": [
                {"name":"Candidate","crate_name":"demo","doc":"","fields":[],"dto_candidate":true},
                {"name":"Enabled","crate_name":"demo","doc":"","fields":[],"dto_candidate":true,"dto_enabled":true}
            ]
        })).unwrap();
        let known = ["Dependency".to_owned()];
        let local = CodecRegistry::for_report(&report, &known, &[]);
        let cross_crate = CodecRegistry::for_report(&report, &known, &known);
        let uses_dto = |registry: &CodecRegistry, name: &str| {
            let CodecPlan::Supported(codec) = registry.classify_arg(&RustType::parse_str(name))
            else {
                panic!("missing type {name}");
            };
            matches!(codec.mode, BoundaryMode::Dto)
        };
        assert!(uses_dto(&local, "Enabled"));
        assert!(!uses_dto(&local, "Candidate"));
        assert!(!uses_dto(&local, "Dependency"));
        assert!(uses_dto(&cross_crate, "Dependency"));
    }
}
