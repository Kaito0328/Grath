use super::markers::functions_by_struct;
use super::*;
pub(super) fn annotate_codec_decisions(report: &mut ApiReport, registry: &CodecRegistry) {
    for block in &mut report.impl_blocks {
        for function in &mut block.functions {
            function.codec_args = function
                .boundary_args()
                .into_iter()
                .filter(|arg| !arg.is_receiver)
                .map(|arg| codec_decision(registry.classify_arg(&arg.rust_type)))
                .collect();
            function.codec_return = Some(codec_decision(
                registry.classify_return(&function.boundary_return()),
            ));
        }
    }
    // marker API structs own cloned FunctionInfo values; copy the annotated
    // version back by struct/name so every generated consumer sees one plan.
    let functions = functions_by_struct(&report.impl_blocks);
    for api in &mut report.crate_apis {
        api.functions = functions.get(&api.api_struct).cloned().unwrap_or_default();
    }
    for api in &mut report.type_apis {
        api.functions = functions.get(&api.api_struct).cloned().unwrap_or_default();
    }
}

fn codec_decision(plan: CodecPlan) -> CodecDecision {
    match plan {
        CodecPlan::Supported(codec) => CodecDecision {
            rust_type: codec.rust_type,
            supported: true,
            mode: Some(codec.mode),
            reason: None,
            recommendation: None,
        },
        CodecPlan::Unsupported(reason) => CodecDecision {
            rust_type: reason.rust_type,
            supported: false,
            mode: None,
            reason: Some(reason.reason),
            recommendation: Some(reason.recommendation),
        },
    }
}

pub(super) fn collect_unsupported_items(
    report: &ApiReport,
    registry: &CodecRegistry,
) -> Vec<UnsupportedItem> {
    let type_api_structs: HashSet<&str> = report
        .type_apis
        .iter()
        .map(|api| api.api_struct.as_str())
        .collect();
    let mut unsupported = Vec::new();

    for block in &report.impl_blocks {
        for func in &block.functions {
            if func.visibility != "pub" {
                continue;
            }

            let args = func.boundary_args();
            if args.len() != func.args.len() {
                unsupported.push(UnsupportedItem {
                    crate_name: block.crate_name.clone(),
                    target_struct: block.target_struct.clone(),
                    function: func.name.clone(),
                    position: "signature".to_string(),
                    rust_type: RustType::Unknown(func.args.join(", ")),
                    reason: "could not recover structured argument metadata".to_string(),
                    recommendation: "regenerate the API spec from the current Rust source"
                        .to_string(),
                });
            }
            if type_api_structs.contains(block.target_struct.as_str())
                && args.iter().any(|arg| arg.is_receiver)
            {
                unsupported.push(UnsupportedItem {
                    crate_name: block.crate_name.clone(),
                    target_struct: block.target_struct.clone(),
                    function: func.name.clone(),
                    position: "receiver".to_string(),
                    rust_type: RustType::parse_str("Self"),
                    reason: "Type API methods must be static; use the marker target type as the first argument instead".to_string(),
                    recommendation: "make the method static and pass the marker target type as its first argument".to_string(),
                });
            }

            for arg in args {
                if arg.is_receiver {
                    continue;
                }
                if let CodecPlan::Unsupported(reason) = registry.classify_arg(&arg.rust_type) {
                    unsupported.push(UnsupportedItem {
                        crate_name: block.crate_name.clone(),
                        target_struct: block.target_struct.clone(),
                        function: func.name.clone(),
                        position: format!("arg:{}", arg.name),
                        rust_type: reason.rust_type,
                        reason: reason.reason,
                        recommendation: reason.recommendation,
                    });
                }
            }

            let ret_ty = func.boundary_return();
            if let CodecPlan::Unsupported(reason) = registry.classify_return(&ret_ty) {
                unsupported.push(UnsupportedItem {
                    crate_name: block.crate_name.clone(),
                    target_struct: block.target_struct.clone(),
                    function: func.name.clone(),
                    position: "return".to_string(),
                    rust_type: reason.rust_type,
                    reason: reason.reason,
                    recommendation: reason.recommendation,
                });
            }
        }
    }

    unsupported
}
