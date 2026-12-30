use super::*;
use super::{bindings::*, sdk::*};
use inspector_lib::{to_ts_ident, ts_api_gen, ts_gen, ts_test_gen};

fn sync(root: &Path) -> Result<()> {
    sync_static_sdk(root)?;
    sync_sdk_wasm_bindings(root)?;
    sync_sdk_type_api_exports(root)
}

fn api_dir(config: &InspectorConfig, output_dir: Option<String>) -> String {
    output_dir
        .or_else(|| config.paths.as_ref().and_then(|p| p.ts_api_dir.clone()))
        .unwrap_or_else(|| "../web-app/generated/client-sdk/src/api".to_string())
}

pub(super) fn generate(job: &Generation, specs_dir: &str) -> Result<()> {
    if let Some(root) = sdk_root_from_generated_dir(Path::new(&api_dir(job.config, None))) {
        sync_static_sdk(&root)?;
    }
    wrappers(job, specs_dir, None, false)?;
    api(job, specs_dir, None, false)?;
    tests(job, specs_dir, DEFAULT_TEST_CASES_DIR, None)
}

pub(crate) fn wrappers(
    job: &Generation,
    specs_dir: &str,
    output_dir: Option<String>,
    standalone: bool,
) -> Result<()> {
    let config = job.config;
    let targets = job.targets;
    let final_output_dir = output_dir
        .or_else(|| config.paths.as_ref().and_then(|p| p.ts_wrapper_dir.clone()))
        .unwrap_or_else(|| "../web-app/generated/client-sdk/src/wrappers".to_string());
    if standalone {
        if let Some(sdk_root) = sdk_root_from_generated_dir(Path::new(&final_output_dir)) {
            sync_static_sdk(&sdk_root)?;
        }
    }
    fs::create_dir_all(&final_output_dir)?;

    for target in targets {
        if !is_real_crate(target) {
            println!("Skipping TS wrapper for {}: not a crates/ member", target);
            continue;
        }
        let json_path = Path::new(specs_dir).join(format!("{}.json", target));
        let ts_path = Path::new(&final_output_dir).join(format!("{}.ts", to_ts_ident(target)));

        if json_path.exists() {
            let report = read_report(&json_path)?;
            println!("Generating TS wrapper for: {} -> {:?}", target, ts_path);
            ts_gen::generate_ts_wrapper(
                &report,
                ts_path.to_str().unwrap(),
                target,
                &config.known_boundary_types,
            )?;
        }
    }
    if standalone {
        if let Some(sdk_root) = sdk_root_from_generated_dir(Path::new(&final_output_dir)) {
            sync_sdk_wasm_bindings(&sdk_root)?;
            sync_sdk_type_api_exports(&sdk_root)?;
        }
    }
    Ok(())
}

pub(crate) fn api(
    job: &Generation,
    specs_dir: &str,
    output_dir: Option<String>,
    standalone: bool,
) -> Result<()> {
    let targets = job.targets;
    let final_output_dir = api_dir(job.config, output_dir);
    let root = sdk_root_from_generated_dir(Path::new(&final_output_dir));
    if standalone {
        if let Some(root) = &root {
            sync(root)?;
        }
    }
    fs::create_dir_all(&final_output_dir)?;

    ts_api_gen::generate_ts_api_runtime(&final_output_dir)?;

    for target in targets {
        if !is_real_crate(target) {
            println!("Skipping TS safe API for {}: not a crates/ member", target);
            continue;
        }
        let json_path = Path::new(specs_dir).join(format!("{}.json", target));
        if json_path.exists() {
            let report = read_report(&json_path)?;
            println!(
                "Generating TS safe API for: {} -> {}",
                target, final_output_dir
            );
            ts_api_gen::generate_ts_api(&report, &final_output_dir, target)?;
        }
    }

    if let Some(root) = root {
        sync(&root)?;
    }
    Ok(())
}

pub(crate) fn tests(
    job: &Generation,
    specs_dir: &str,
    cases_dir: &str,
    output_dir: Option<String>,
) -> Result<()> {
    let config = job.config;
    let targets = job.targets;
    let final_output_dir = output_dir
        .or_else(|| config.paths.as_ref().and_then(|p| p.ts_test_dir.clone()))
        .unwrap_or_else(|| "../web-app/generated/client-sdk/src/tests".to_string());
    fs::create_dir_all(&final_output_dir)?;

    for target in targets {
        if !is_real_crate(target) {
            println!("Skipping TS tests for {}: not a crates/ member", target);
            continue;
        }
        let json_path = Path::new(specs_dir).join(format!("{}.json", target));
        let yaml_path = Path::new(cases_dir).join(format!("{}.yml", target));
        let ts_path = Path::new(&final_output_dir).join(format!("{}.test.ts", to_ts_ident(target)));

        if json_path.exists() && yaml_path.exists() {
            let report = read_report(&json_path)?;
            println!("Generating TS tests for: {} -> {:?}", target, ts_path);
            ts_test_gen::generate_ts_test_with_boundary_types(
                &report,
                yaml_path.to_str().unwrap(),
                ts_path.to_str().unwrap(),
                target,
                &config.known_boundary_types,
            )?;
        } else {
            println!("Skipping {}: Missing json or yaml.", target);
        }
    }

    Ok(())
}
