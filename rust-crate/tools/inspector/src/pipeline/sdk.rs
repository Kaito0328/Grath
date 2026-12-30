use super::bindings::sync_sdk_generated_api_exports;
use super::*;
fn static_sdk_should_overwrite(rel_path: &Path) -> bool {
    let rel = rel_path.to_string_lossy().replace('\\', "/");
    rel == "package.json"
        || rel == "src/index.ts"
        || (rel.starts_with("src/api/") && rel.ends_with(".ts"))
}

const STATIC_SDK_NO_CHECK: &str = "// @ts-nocheck\n";

/// Static SDK files are intentionally incomplete: they reference generated
/// wrappers and `wasm-lib`. Keep editor support for their `.ts` source files
/// while removing this static-only diagnostic directive from generated output.
fn static_sdk_content_for_output(content: &str) -> &str {
    content.strip_prefix(STATIC_SDK_NO_CHECK).unwrap_or(content)
}

fn copy_static_sdk_recursive(src: &Path, dst: &Path, rel: &Path) -> Result<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let child_rel = rel.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_static_sdk_recursive(&src_path, &dst.join(entry.file_name()), &child_rel)?;
        } else {
            let dst_path = dst.join(entry.file_name());
            if dst_path.exists() && !static_sdk_should_overwrite(&child_rel) {
                continue;
            }
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent)?;
            }
            if src_path
                .extension()
                .and_then(|extension| extension.to_str())
                == Some("ts")
            {
                let content = fs::read_to_string(&src_path)?;
                fs::write(&dst_path, static_sdk_content_for_output(&content))?;
            } else {
                fs::copy(&src_path, &dst_path)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn sdk_root_from_generated_dir(dir: &Path) -> Option<PathBuf> {
    let parent = dir.parent()?;
    if parent.file_name().and_then(|name| name.to_str()) == Some("src") {
        return parent.parent().map(Path::to_path_buf);
    }
    if dir.file_name().and_then(|name| name.to_str()) == Some("wasm-pkg") {
        return dir.parent().map(Path::to_path_buf);
    }
    Some(dir.to_path_buf())
}

pub(crate) fn sync_static_sdk(root: &Path) -> Result<()> {
    let static_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("static-sdk/client-sdk")
        .canonicalize()?;
    copy_static_sdk_recursive(&static_root, root, Path::new(""))?;
    sync_sdk_generated_api_exports(root)?;
    Ok(())
}

#[cfg(test)]
mod static_sdk_tests {
    use super::*;

    #[test]
    fn strips_static_only_typecheck_directive() {
        assert_eq!(
            static_sdk_content_for_output("// @ts-nocheck\nexport const value = 1;\n"),
            "export const value = 1;\n"
        );
        assert_eq!(
            static_sdk_content_for_output("export const value = 1;\n"),
            "export const value = 1;\n"
        );
    }
}
