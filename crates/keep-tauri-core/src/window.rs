use std::path::PathBuf;
use tauri::{App, WebviewWindow, WebviewWindowBuilder};

use crate::portable::webview_data_dir;

#[derive(Debug, Clone, Default)]
pub struct SuiteWindowOptions {
    pub title: Option<String>,
    /// Optional root folder used to isolate Windows WebView2 user-data under `.private/webview`.
    pub webview_root: Option<PathBuf>,
    /// Extra initialization JS run before document load.
    pub extra_init_script: Option<String>,
}

/// Creates the main Tauri window using the unified 知系 · Keep Suite frameless blank overlay shell:
/// - Windows: frameless (`decorations = false`), isolated `.private/webview` user-data dir, platform hint
/// - macOS: Overlay titlebar with hidden native title so top-left baked lockups have clean headroom
/// - Mobile / Linux: builds directly from `tauri.conf.json` window config
pub fn build_suite_main_window(
    app: &App,
    opts: SuiteWindowOptions,
) -> Result<WebviewWindow, tauri::Error> {
    let config = &app.config().app.windows[0];
    let mut builder = WebviewWindowBuilder::from_config(app, config)?;

    if let Some(title) = opts.title {
        if !title.trim().is_empty() {
            builder = builder.title(title);
        }
    }

    #[cfg(windows)]
    {
        if let Some(root) = opts.webview_root {
            builder = builder.data_directory(webview_data_dir(&root));
        }
        builder = builder
            .decorations(false)
            .initialization_script("window.__KEEP_PLATFORM__ = 'windows';");
    }

    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true)
            .initialization_script("window.__KEEP_PLATFORM__ = 'macos';");
    }

    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        builder = builder.initialization_script("window.__KEEP_PLATFORM__ = 'linux';");
    }

    if let Some(script) = opts.extra_init_script {
        if !script.trim().is_empty() {
            builder = builder.initialization_script(script);
        }
    }

    builder.build()
}
