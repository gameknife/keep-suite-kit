use std::path::{Path, PathBuf};

/// Resolves the anchor directory containing the running executable
/// (or the parent directory of the `.app` bundle on macOS).
pub fn resolve_executable_anchor_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;

    if cfg!(target_os = "macos") {
        let is_macos_bin = exe_dir
            .file_name()
            .and_then(|v| v.to_str())
            .map(|v| v == "MacOS")
            .unwrap_or(false);
        if is_macos_bin {
            if let Some(contents_dir) = exe_dir.parent() {
                let is_contents = contents_dir
                    .file_name()
                    .and_then(|v| v.to_str())
                    .map(|v| v == "Contents")
                    .unwrap_or(false);
                if is_contents {
                    if let Some(app_bundle_dir) = contents_dir.parent() {
                        let is_app = app_bundle_dir
                            .extension()
                            .and_then(|v| v.to_str())
                            .map(|v| v.eq_ignore_ascii_case("app"))
                            .unwrap_or(false);
                        if is_app {
                            if let Some(anchor) = app_bundle_dir.parent() {
                                return Some(anchor.to_path_buf());
                            }
                        }
                    }
                }
            }
        }
    }

    Some(exe_dir.to_path_buf())
}

/// Checks whether portable mode is requested via env var or marker/data files next to the executable.
pub fn is_portable_dir(anchor_dir: &Path, env_var: &str, marker_files: &[&str]) -> bool {
    if !env_var.is_empty()
        && std::env::var(env_var)
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false)
    {
        return true;
    }
    marker_files
        .iter()
        .any(|name| anchor_dir.join(name).exists())
}

/// Unified Windows WebView2 isolated user-data directory next to app data root.
pub fn webview_data_dir(root: &Path) -> PathBuf {
    root.join(".private").join("webview")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webview_data_dir_joins_private_webview() {
        let dir = webview_data_dir(Path::new("/tmp/keep"));
        assert!(dir.ends_with(".private/webview") || dir.ends_with(".private\\webview"));
    }
}
