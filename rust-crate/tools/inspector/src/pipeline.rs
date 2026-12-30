mod bindings;
mod sdk;
pub(crate) mod typescript;
pub(crate) mod wasm;

use anyhow::Result;
use inspector_lib::{
    error_message_gen, notion, parser, test_gen, to_rust_ident,
    types::{ApiReport, InspectorConfig},
    DEFAULT_CRATES_DIR, DEFAULT_RUNNER_DIR, DEFAULT_SPECS_DIR, DEFAULT_TEST_CASES_DIR,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) struct Generation<'a> {
    pub targets: &'a [String],
    pub config: &'a InspectorConfig,
}

/// Formats files fully owned by Inspector after generation.
///
/// Keeping generated Rust source rustfmt-formatted is required for two
/// reasons: `cargo fmt -- --check` must pass on a fresh checkout, and a second
/// Inspector run must not recreate a formatting-only Git diff.
fn format_generated_rust_files(paths: impl IntoIterator<Item = PathBuf>) -> Result<()> {
    let mut paths: Vec<PathBuf> = paths.into_iter().filter(|path| path.is_file()).collect();
    paths.sort();
    paths.dedup();

    if paths.is_empty() {
        return Ok(());
    }

    let status = Command::new("rustfmt").args(&paths).status()?;
    if !status.success() {
        anyhow::bail!("rustfmt failed for Inspector-generated Rust files");
    }
    Ok(())
}

fn replace_generated_block(content: &str, begin: &str, end: &str, body: &str) -> Result<String> {
    let start = content
        .find(begin)
        .ok_or_else(|| anyhow::anyhow!("generated ownership marker is missing: {begin}"))?;
    let after_begin = start + begin.len();
    let end_offset = content[after_begin..]
        .find(end)
        .ok_or_else(|| anyhow::anyhow!("generated ownership marker is missing: {end}"))?;
    let finish = after_begin + end_offset;
    Ok(format!(
        "{}{}{}",
        &content[..after_begin],
        body,
        &content[finish..]
    ))
}

fn read_report(path: &Path) -> Result<ApiReport> {
    use anyhow::Context;
    let content =
        fs::read_to_string(path).with_context(|| format!("Cannot read {}", path.display()))?;
    serde_json::from_str(&content).with_context(|| format!("Invalid spec {}", path.display()))
}

fn is_real_crate(target: &str) -> bool {
    Path::new(DEFAULT_CRATES_DIR)
        .join(target)
        .join("Cargo.toml")
        .exists()
}

impl Generation<'_> {
    pub(crate) fn specs(&self, source_dir: &str, output_dir: &str, validate: bool) -> Result<()> {
        let targets = self.targets;
        fs::create_dir_all(output_dir)?;
        for target in targets {
            let output_path = Path::new(output_dir).join(format!("{target}.json"));
            parser::run(
                source_dir,
                output_path.to_str().unwrap(),
                target,
                self.config,
            )?;
            if validate && targets.len() == 1 && target != "test-cases" && is_real_crate(target) {
                let report = read_report(&output_path)?;
                if report.crate_apis.is_empty() && report.type_apis.is_empty() {
                    anyhow::bail!(
                        "crate '{}' has no API marker; implement GrathCrateApi or GrathTypeApi before running inspector dev",
                        target
                    );
                }
            }
        }

        Ok(())
    }

    pub(crate) fn errors(&self, specs_dir: &str, output_file: Option<String>) -> Result<()> {
        let targets = self.targets;
        for target in targets {
            let out_path = if target == "common" {
                "../web-app/src/shared/errors/commonErrorCodeMessages.generated.ts".to_string()
            } else {
                format!(
                    "../web-app/src/features/{}/config/errorCodeMessages.generated.ts",
                    target
                )
            };
            let out_path = output_file.clone().unwrap_or(out_path);
            error_message_gen::generate_error_code_messages_for_crate(
                error_message_gen::GenerateArgs {
                    crate_name: target.clone(),
                    specs_dir: specs_dir.to_string(),
                    output_file: out_path.clone(),
                },
            )?;

            // Scaffold the corresponding (non-generated) config file if missing.
            let generated_path = Path::new(&out_path);
            error_message_gen::ensure_error_code_messages_config_for_crate(target, generated_path)?;
        }

        Ok(())
    }

    pub(crate) fn runners(&self, specs_dir: &str, runner_dir: &str) -> Result<()> {
        let targets = self.targets;
        let config = self.config;
        fs::create_dir_all(runner_dir)?;
        // A partial generation run may update only one crate, but shared generated
        // files (most notably the integration-test dispatcher) must retain every
        // currently configured target. Include an explicitly requested crate as it
        // may not have a YAML file yet.
        let mut dispatcher_targets = config.target_crates.clone();
        dispatcher_targets.extend(targets.iter().cloned());
        dispatcher_targets.sort();
        dispatcher_targets.dedup();
        for target in targets {
            let json_path = Path::new(specs_dir).join(format!("{}.json", target));
            let rs_path =
                Path::new(runner_dir).join(format!("runner_{}.rs", to_rust_ident(target)));

            if json_path.exists() {
                let report = read_report(&json_path)?;
                test_gen::generate_runner(&report, rs_path.to_str().unwrap(), config, target)?;
            }
        }
        test_gen::generate_dispatcher(runner_dir, &dispatcher_targets)?;
        let runner_paths = targets
            .iter()
            .map(|target| {
                Path::new(runner_dir).join(format!("runner_{}.rs", to_rust_ident(target)))
            })
            .chain(std::iter::once(Path::new(runner_dir).join("mod.rs")));
        format_generated_rust_files(runner_paths)?;

        Ok(())
    }

    pub(crate) async fn run(&self, include_notion: bool) -> Result<()> {
        let targets = self.targets;
        let specs_dir = DEFAULT_SPECS_DIR;
        if targets.len() == 1 && targets[0] != "test-cases" && !is_real_crate(&targets[0]) {
            anyhow::bail!(
                "crate '{}' is not present under {}/; create its Cargo.toml before running inspector dev",
                targets[0],
                DEFAULT_CRATES_DIR
            );
        }

        println!("Generating JSON specs...");

        self.specs(DEFAULT_CRATES_DIR, specs_dir, true)?;
        wasm::sync_wasm_crate_dependencies(targets)?;
        self.errors(specs_dir, None)?;
        let crates = targets
            .iter()
            .filter(|t| is_real_crate(t))
            .cloned()
            .collect::<Vec<_>>();
        let active = Generation {
            targets: &crates,
            config: self.config,
        };
        active.runners(specs_dir, DEFAULT_RUNNER_DIR)?;
        wasm::generate(&active, specs_dir, "wasm/src", wasm::Mode::Pipeline)?;
        wasm::build(self.config, "wasm", None)?;
        typescript::generate(&active, specs_dir)?;

        if include_notion {
            println!("\n--- Sync/Fetch (Notion, optional) ---");

            if std::env::var("NOTION_API_KEY").is_ok() {
                let mut syncer = notion::NotionSyncer::new().await?;
                for target in targets {
                    let json_path = Path::new(specs_dir).join(format!("{}.json", target));
                    println!("Syncing {}...", target);

                    let report = read_report(&json_path)?;
                    syncer.sync_code(&report).await?;
                }

                let syncer = notion::NotionSyncer::new().await?;
                syncer
                    .fetch_test_cases_to_yaml(DEFAULT_TEST_CASES_DIR)
                    .await?;
            } else {
                println!("Skipping Notion sync/fetch: NOTION_API_KEY is not set");
            }
        }

        Ok(())
    }
}
