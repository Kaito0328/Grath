use super::*;
use inspector_lib::{wasm_dto_gen, wasm_gen};
/// `wasm-pack` writes a `.gitignore` containing `*` into its output directory.
/// The browser deployment consumes this generated package directly, so retain
/// it as a normal tracked artifact rather than silently ignoring every file.
fn remove_wasm_pkg_gitignore(output_dir: &Path) -> Result<()> {
    let ignore_path = output_dir.join(".gitignore");
    if ignore_path.exists() {
        fs::remove_file(&ignore_path)?;
        println!("Removed wasm-pack ignore file at {:?}", ignore_path);
    }
    Ok(())
}

const GENERATED_DEPS_BEGIN: &str = "# <inspector:crate-dependencies>";
const GENERATED_DEPS_END: &str = "# </inspector:crate-dependencies>";
/// Synchronize only inspector-owned dependency entries. Existing hand-written
/// entries remain untouched, which prevents an incremental `dev -n` run from
/// overwriting historical wasm configuration.
pub(crate) fn sync_wasm_crate_dependencies(targets: &[String]) -> Result<()> {
    let path = Path::new("wasm/Cargo.toml");
    let content = fs::read_to_string(path)?;
    let mut missing = Vec::new();
    for target in targets {
        // YAML-only aggregation target; it is not a Cargo crate.
        if target == "test-cases" {
            continue;
        }
        let manifest = Path::new(DEFAULT_CRATES_DIR)
            .join(target)
            .join("Cargo.toml");
        if !manifest.exists() {
            anyhow::bail!("crate '{}' is not present at {:?}", target, manifest);
        }
        let key = format!("{} =", target);
        let generated_key = format!("{} =", to_rust_ident(target));
        if !content.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with(&key) || trimmed.starts_with(&generated_key)
        }) {
            missing.push(target.clone());
        }
    }
    if missing.is_empty() {
        return Ok(());
    }
    let updated = if content.contains(GENERATED_DEPS_BEGIN) {
        let start = content.find(GENERATED_DEPS_BEGIN).expect("marker checked")
            + GENERATED_DEPS_BEGIN.len();
        let end = start
            + content[start..]
                .find(GENERATED_DEPS_END)
                .expect("marker checked");
        let existing_entries = content[start..end].trim();
        let additions = missing
            .iter()
            .map(|name| format!("{} = {{ path = \"../crates/{}\" }}", name, name))
            .collect::<Vec<_>>()
            .join("\n");
        let entries = if existing_entries.is_empty() {
            additions
        } else {
            format!("{}\n{}", existing_entries, additions)
        };
        replace_generated_block(
            &content,
            GENERATED_DEPS_BEGIN,
            GENERATED_DEPS_END,
            &format!("\n{}\n", entries),
        )?
    } else {
        let entries = missing
            .iter()
            .map(|name| format!("{} = {{ path = \"../crates/{}\" }}", name, name))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{}\n{}\n{}\n{}\n",
            content.trim_end(),
            GENERATED_DEPS_BEGIN,
            entries,
            GENERATED_DEPS_END
        )
    };
    fs::write(path, updated)?;
    println!("Synchronized WASM dependencies: {}", missing.join(", "));
    Ok(())
}

// wasm-pack は相対パスを wasm crate から解決するため、先に絶対パスにする。
fn package_dir(config: &InspectorConfig, output_dir: Option<String>) -> PathBuf {
    let path = output_dir
        .or_else(|| config.paths.as_ref()?.wasm_output_dir.clone())
        .unwrap_or_else(|| "../web-app/generated/client-sdk/wasm-pkg".into());
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

pub(crate) fn build(
    config: &InspectorConfig,
    crate_dir: &str,
    output_dir: Option<String>,
) -> Result<()> {
    println!("Building Wasm package...");

    let final_out_dir = package_dir(config, output_dir);
    let status = Command::new("wasm-pack")
        .args(["build", crate_dir, "--target", "bundler", "--out-dir"])
        .arg(&final_out_dir)
        .status()?;

    if !status.success() {
        anyhow::bail!("wasm-pack build failed");
    }
    remove_wasm_pkg_gitignore(&final_out_dir)?;
    println!("Wasm build complete! Output: {}", final_out_dir.display());

    Ok(())
}

pub(crate) enum Mode {
    Standalone,
    Pipeline,
}

pub(crate) fn generate(
    job: &Generation,
    specs_dir: &str,
    output_dir: &str,
    mode: Mode,
) -> Result<()> {
    let targets = job.targets;
    let config = job.config;
    let mut generated_wasm_paths = Vec::new();
    fs::create_dir_all(output_dir)?;
    let mut modules = Vec::new();
    let mut extra = Vec::new();
    for target in targets {
        let target_ident = to_rust_ident(target);
        let json_path = Path::new(specs_dir).join(format!("{}.json", target));
        let rs_path = Path::new(output_dir).join(format!("{}.rs", target_ident));
        if json_path.exists() {
            let report = read_report(&json_path)?;
            wasm_gen::generate_wasm_lib(&report, rs_path.to_str().unwrap(), config, target)?;
            generated_wasm_paths.push(rs_path);

            if matches!(mode, Mode::Pipeline) {
                modules.push(target_ident.clone());
                // Generate DTO-only wasm exports (pure DTO boundary) when supported.
                let dto_module_path =
                    Path::new(output_dir).join(format!("{}_dto.rs", target_ident));
                if dto_module_path.exists() {
                    let dto_exports_path = Path::new(output_dir)
                        .join(format!("{}_dto.exports.generated.rs", target_ident))
                        .to_string_lossy()
                        .to_string();
                    wasm_dto_gen::generate_wasm_dto_exports(
                        &report,
                        dto_module_path.to_str().unwrap(),
                        &dto_exports_path,
                        target,
                    )?;
                    generated_wasm_paths.push(PathBuf::from(dto_exports_path));
                    extra.push(format!("{target_ident}_dto"));
                }
            }
        }
    }
    if matches!(mode, Mode::Standalone) {
        modules.extend(targets.iter().map(|s| to_rust_ident(s)));
        extra.push("solver_manual".into());
    }
    let lib = Path::new(output_dir).join("lib.rs");
    let existing = fs::read_to_string(&lib).unwrap_or_default();
    fs::write(
        &lib,
        merge_modules(existing, modules.into_iter().chain(extra)),
    )?;
    generated_wasm_paths.push(lib);
    format_generated_rust_files(generated_wasm_paths)
}

fn merge_modules(mut existing: String, modules: impl Iterator<Item = String>) -> String {
    if !existing.ends_with('\n') && !existing.is_empty() {
        existing.push('\n');
    }
    let re_mod =
        regex::Regex::new(r"^\s*pub\s+mod\s+([a-zA-Z0-9_]+)\s*;\s*$").expect("valid regex");
    let mut present: std::collections::HashSet<String> = existing
        .lines()
        .filter_map(|l| re_mod.captures(l).map(|c| c[1].to_string()))
        .collect();

    for ident in modules {
        if present.insert(ident.clone()) {
            existing.push_str(&format!("pub mod {ident};\n"));
        }
    }
    existing
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn package_directory_respects_config_and_cli_override() {
        let config: InspectorConfig =
            serde_json::from_str(r#"{"paths":{"wasm_output_dir":"custom/pkg"}}"#).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(package_dir(&config, None), root.join("custom/pkg"));
        let path = std::env::temp_dir().join("wasm-pkg");
        assert_eq!(
            package_dir(&config, Some(path.to_string_lossy().into_owned())),
            path
        );
        assert_eq!(
            package_dir(&InspectorConfig::default(), None).join(".gitignore"),
            root.join("../web-app/generated/client-sdk/wasm-pkg/.gitignore")
        );
    }

    #[test]
    fn merging_modules_preserves_manual_code_and_is_idempotent() {
        let src = "pub mod hand_written;\n// retained";
        let modules = || {
            ["hand_written", "new_api", "new_api"]
                .into_iter()
                .map(String::from)
        };
        let once = merge_modules(src.into(), modules());
        assert_eq!(once, format!("{src}\npub mod new_api;\n"));
        assert_eq!(merge_modules(once.clone(), modules()), once);
    }
}
