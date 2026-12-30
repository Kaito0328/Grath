mod cli;
mod pipeline;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use dotenv::dotenv;
use inspector_lib::{
    known_boundary_types_from_specs, known_dto_types_from_specs, load_config, notion,
    resolve_targets, types::ApiReport, DEFAULT_SPECS_DIR,
};
use pipeline::{typescript, wasm, Generation};
use std::{fs, path::Path, process::Command};

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let cli = Cli::parse();

    // Run relative to the rust-crate root regardless of current working directory.
    // This keeps auto-discovery and default relative paths stable.
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()?;
    std::env::set_current_dir(&root_dir)?;

    // 1. 設定読み込み
    let mut config = load_config(&cli.config);
    // 2. ターゲット解決
    resolve_targets(&mut config, &root_dir);
    config.known_boundary_types = known_boundary_types_from_specs(DEFAULT_SPECS_DIR);
    config.known_dto_types = known_dto_types_from_specs(DEFAULT_SPECS_DIR);

    let targets = cli
        .crate_name
        .clone()
        .map(|n| vec![n])
        .unwrap_or_else(|| config.target_crates.clone());
    let generation = Generation {
        targets: &targets,
        config: &config,
    };
    match cli.command.unwrap_or(Commands::Dev) {
        Commands::Dev => generation.run(false).await?,
        Commands::Full => generation.run(true).await?,
        Commands::Spec {
            source_dir,
            output_dir,
        } => generation.specs(&source_dir, &output_dir, false)?,
        Commands::Runner {
            specs_dir,
            output_dir,
        } => generation.runners(&specs_dir, &output_dir)?,
        Commands::WasmGen {
            specs_dir,
            output_dir,
        } => wasm::generate(&generation, &specs_dir, &output_dir, wasm::Mode::Standalone)?,
        Commands::WasmBuild {
            crate_dir,
            output_dir,
        } => wasm::build(&config, &crate_dir, output_dir)?,
        Commands::Ts {
            specs_dir,
            output_dir,
        } => typescript::wrappers(&generation, &specs_dir, output_dir, true)?,
        Commands::TsApi {
            specs_dir,
            output_dir,
        } => typescript::api(&generation, &specs_dir, output_dir, true)?,
        Commands::TsTest {
            specs_dir,
            cases_dir,
            output_dir,
        } => typescript::tests(&generation, &specs_dir, &cases_dir, output_dir)?,
        Commands::ErrorMessages {
            specs_dir,
            output_file,
        } => generation.errors(&specs_dir, output_file)?,
        Commands::Sync { specs_dir } => {
            let crate_name = cli
                .crate_name
                .clone()
                .ok_or_else(|| anyhow::anyhow!("--crate-name (-n) is required for `sync`"))?;
            let json_path = Path::new(&specs_dir).join(format!("{}.json", crate_name));
            let content = fs::read_to_string(json_path)?;
            let report: ApiReport = serde_json::from_str(&content)?;
            let mut syncer = notion::NotionSyncer::new().await?;
            syncer.sync_code(&report).await?;
        }

        Commands::FetchTests { output_dir } => {
            let syncer = notion::NotionSyncer::new().await?;
            syncer.fetch_test_cases_to_yaml(&output_dir).await?;
        }
        Commands::PushTests { input_dir } => {
            let syncer = notion::NotionSyncer::new().await?;
            syncer.push_yaml_to_notion(&input_dir).await?;
        }
        Commands::Test { output_dir } => {
            println!("--- Fetching Tests ---");
            let syncer = notion::NotionSyncer::new().await?;
            syncer.fetch_test_cases_to_yaml(&output_dir).await?;
            println!("\n--- Running Integration Tests ---");
            let status = Command::new("cargo")
                .args(["test", "-p", "integration-tests"])
                .status()?;
            if !status.success() {
                anyhow::bail!("Tests failed!");
            }
        }
    }

    Ok(())
}
