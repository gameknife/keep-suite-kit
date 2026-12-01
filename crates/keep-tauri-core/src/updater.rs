//! Self-updater shared by the Keep Suite desktop apps.
//!
//! Each GitHub release publishes a `latest.json` manifest next to the build
//! artifacts. The manifest lists, per platform, the download URL and a minisign
//! signature produced by `tauri signer sign` with the suite release key. The
//! public half of that key is compiled in below, so a download is only ever
//! installed if it was signed by the release workflow.
//!
//! Install strategy keeps the apps portable:
//! - Windows: the new `.exe` is written next to the running one, the running
//!   file is renamed to `*.old` (Windows allows renaming a running image), and
//!   the new file takes its place. `*.old` is removed on the next start.
//! - macOS: the signed `.app.tar.gz` is unpacked beside the running bundle and
//!   swapped in with two renames, so a failure leaves the original app intact.

use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

/// Public key of the Keep Suite release signing key (`tauri signer generate`).
pub const SUITE_UPDATER_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDg1QUI3Qjg1MEU5RTcwMDkKUldRSmNKNE9oWHVyaFlmODhaS2p2NTRyL0dETC9aMXprN1R0ajNKZ2IyUTU3VytDWWxHRDZndTgK";

/// Event emitted while an update downloads: `{ downloaded, total }` in bytes.
pub const PROGRESS_EVENT: &str = "keep-update-progress";

/// Managed state each app registers with its own release manifest URL.
pub struct UpdaterConfig {
    manifest_url: String,
    releases_url: String,
    pubkey: String,
}

impl UpdaterConfig {
    /// `repo` is the GitHub `owner/name`; the manifest is read from the latest release.
    pub fn github(repo: &str) -> Self {
        Self {
            manifest_url: format!("https://github.com/{repo}/releases/latest/download/latest.json"),
            releases_url: format!("https://github.com/{repo}/releases/latest"),
            pubkey: SUITE_UPDATER_PUBKEY.to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    notes_url: Option<String>,
    #[serde(default)]
    pub_date: Option<String>,
    platforms: std::collections::HashMap<String, PlatformAsset>,
}

#[derive(Debug, Clone, Deserialize)]
struct PlatformAsset {
    url: String,
    signature: String,
}

/// What the UI needs to offer an update.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub version: String,
    pub notes_url: Option<String>,
    pub pub_date: Option<String>,
}

#[derive(Clone, Serialize)]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

/// Manifest key for the running platform, or `None` where self-update is unsupported.
fn platform_key() -> Option<&'static str> {
    if cfg!(target_os = "windows") {
        Some("windows-x86_64")
    } else if cfg!(target_os = "macos") {
        Some("darwin-universal")
    } else {
        None
    }
}

/// Debug builds never update themselves unless `KEEP_UPDATER_FORCE=1`.
fn updates_enabled() -> bool {
    platform_key().is_some()
        && (!cfg!(debug_assertions) || std::env::var("KEEP_UPDATER_FORCE").as_deref() == Ok("1"))
}

fn http() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("keep-suite-updater/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| format!("无法初始化网络：{e}"))
}

fn fetch_manifest(client: &reqwest::blocking::Client, url: &str) -> Result<Manifest, String> {
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("无法连接更新服务器：{e}"))?;
    if !resp.status().is_success() {
        return Err(format!("读取更新信息失败（HTTP {}）", resp.status().as_u16()));
    }
    resp.json::<Manifest>()
        .map_err(|e| format!("更新信息格式不正确：{e}"))
}

fn newer(manifest: &Manifest, current: &str) -> Result<bool, String> {
    let remote = semver::Version::parse(manifest.version.trim_start_matches('v'))
        .map_err(|e| format!("无法识别新版本号 {}：{e}", manifest.version))?;
    let local = semver::Version::parse(current).map_err(|e| format!("无法识别当前版本号：{e}"))?;
    Ok(remote > local)
}

fn current_version<R: Runtime>(app: &AppHandle<R>) -> String {
    app.package_info().version.to_string()
}

fn check_blocking(url: &str, current: &str) -> Result<Option<(Manifest, PlatformAsset)>, String> {
    let Some(key) = platform_key() else { return Ok(None) };
    let manifest = fetch_manifest(&http()?, url)?;
    if !newer(&manifest, current)? {
        return Ok(None);
    }
    let asset = manifest
        .platforms
        .get(key)
        .cloned()
        .ok_or_else(|| format!("新版本 {} 暂未提供当前平台的更新包", manifest.version))?;
    Ok(Some((manifest, asset)))
}

/// Verifies `data` against a tauri-signer signature (both values are base64 of minisign text).
fn verify_signature(data: &[u8], signature_b64: &str, pubkey_b64: &str) -> Result<(), String> {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let decode = |v: &str, what: &str| -> Result<String, String> {
        let raw = b64.decode(v.trim()).map_err(|_| format!("{what}不是有效的 base64"))?;
        String::from_utf8(raw).map_err(|_| format!("{what}编码无效"))
    };
    let pk = minisign_verify::PublicKey::decode(&decode(pubkey_b64, "公钥")?)
        .map_err(|e| format!("更新公钥无效：{e}"))?;
    let sig = minisign_verify::Signature::decode(&decode(signature_b64, "签名")?)
        .map_err(|e| format!("更新签名无效：{e}"))?;
    pk.verify(data, &sig, true)
        .map_err(|_| "更新包签名校验失败，已取消安装。".to_string())
}

fn download<R: Runtime>(
    app: &AppHandle<R>,
    client: &reqwest::blocking::Client,
    url: &str,
) -> Result<Vec<u8>, String> {
    let mut resp = client
        .get(url)
        .send()
        .map_err(|e| format!("下载更新失败：{e}"))?;
    if !resp.status().is_success() {
        return Err(format!("下载更新失败（HTTP {}）", resp.status().as_u16()));
    }
    let total = resp.content_length();
    let mut data = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut buf = vec![0u8; 256 * 1024];
    let mut last_emit = 0u64;
    loop {
        let n = resp.read(&mut buf).map_err(|e| format!("下载中断：{e}"))?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        let downloaded = data.len() as u64;
        if downloaded - last_emit >= 512 * 1024 {
            last_emit = downloaded;
            let _ = app.emit(PROGRESS_EVENT, Progress { downloaded, total });
        }
    }
    let _ = app.emit(PROGRESS_EVENT, Progress { downloaded: data.len() as u64, total });
    Ok(data)
}

fn sibling(path: &Path, suffix: &str) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or_else(|| "无法确定应用文件名".to_string())?;
    Ok(path.with_file_name(format!("{name}{suffix}")))
}

fn permission_hint(e: std::io::Error, where_: &Path) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        format!(
            "没有权限写入 {}。请把应用放到可写的文件夹（macOS 请拖入「应用程序」），或手动下载新版本。",
            where_.display()
        )
    } else {
        format!("安装更新失败：{e}")
    }
}

#[cfg(target_os = "windows")]
fn install(data: &[u8]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("无法定位应用：{e}"))?;
    let staged = sibling(&exe, ".download")?;
    let old = sibling(&exe, ".old")?;
    std::fs::write(&staged, data).map_err(|e| permission_hint(e, &staged))?;
    let _ = std::fs::remove_file(&old);
    if let Err(e) = std::fs::rename(&exe, &old) {
        let _ = std::fs::remove_file(&staged);
        return Err(permission_hint(e, &exe));
    }
    if let Err(e) = std::fs::rename(&staged, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(permission_hint(e, &exe));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn app_bundle() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("无法定位应用：{e}"))?;
    exe.ancestors()
        .find(|p| p.extension().and_then(|v| v.to_str()) == Some("app"))
        .map(Path::to_path_buf)
        .ok_or_else(|| "当前不是以 .app 方式运行，无法自动更新。".to_string())
}

#[cfg(target_os = "macos")]
fn install(data: &[u8]) -> Result<(), String> {
    let bundle = app_bundle()?;
    if bundle.to_string_lossy().contains("/AppTranslocation/") {
        return Err("应用正在从下载位置以只读方式运行。请先把它拖入「应用程序」文件夹，再检查更新。".into());
    }
    let parent = bundle.parent().ok_or("无法定位应用所在文件夹")?;
    let pid = std::process::id();
    let staging = parent.join(format!(".keep-update-{pid}"));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| permission_hint(e, parent))?;

    let unpack = || -> Result<PathBuf, String> {
        let gz = flate2::read::GzDecoder::new(data);
        tar::Archive::new(gz)
            .unpack(&staging)
            .map_err(|e| format!("解压更新包失败：{e}"))?;
        std::fs::read_dir(&staging)
            .map_err(|e| format!("读取更新包失败：{e}"))?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| p.extension().and_then(|v| v.to_str()) == Some("app"))
            .ok_or_else(|| "更新包中没有找到应用".to_string())
    };
    let new_app = match unpack() {
        Ok(p) => p,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
    };

    let backup = sibling(&bundle, &format!(".old-{pid}"))?;
    if let Err(e) = std::fs::rename(&bundle, &backup) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(permission_hint(e, &bundle));
    }
    if let Err(e) = std::fs::rename(&new_app, &bundle) {
        let _ = std::fs::rename(&backup, &bundle);
        let _ = std::fs::remove_dir_all(&staging);
        return Err(permission_hint(e, &bundle));
    }
    let _ = std::fs::remove_dir_all(&backup);
    let _ = std::fs::remove_dir_all(&staging);
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn install(_data: &[u8]) -> Result<(), String> {
    Err("当前平台暂不支持自动更新。".into())
}

/// Removes leftovers of a previous update. Call once during app setup.
pub fn cleanup_previous_update() {
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe() {
        if let Ok(old) = sibling(&exe, ".old") {
            let _ = std::fs::remove_file(old);
        }
        if let Ok(staged) = sibling(&exe, ".download") {
            let _ = std::fs::remove_file(staged);
        }
    }
}

/// Returns the available update, or `None` when up to date or unsupported.
#[tauri::command]
pub async fn keep_update_check<R: Runtime>(
    app: AppHandle<R>,
    config: State<'_, UpdaterConfig>,
) -> Result<Option<UpdateInfo>, String> {
    if !updates_enabled() {
        return Ok(None);
    }
    let url = config.manifest_url.clone();
    let current = current_version(&app);
    tauri::async_runtime::spawn_blocking(move || {
        Ok(check_blocking(&url, &current)?.map(|(m, _)| UpdateInfo {
            current_version: current,
            version: m.version.trim_start_matches('v').to_string(),
            notes_url: m.notes_url,
            pub_date: m.pub_date,
        }))
    })
    .await
    .map_err(|e| format!("检查更新失败：{e}"))?
}

/// Downloads, verifies and installs the latest update, then restarts the app.
#[tauri::command]
pub async fn keep_update_install<R: Runtime>(
    app: AppHandle<R>,
    config: State<'_, UpdaterConfig>,
) -> Result<(), String> {
    if !updates_enabled() {
        return Err("当前版本不支持自动更新。".into());
    }
    let url = config.manifest_url.clone();
    let pubkey = config.pubkey.clone();
    let current = current_version(&app);
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let (_, asset) = check_blocking(&url, &current)?.ok_or("已经是最新版本。")?;
        let data = download(&handle, &http()?, &asset.url)?;
        verify_signature(&data, &asset.signature, &pubkey)?;
        install(&data)
    })
    .await
    .map_err(|e| format!("安装更新失败：{e}"))??;
    app.restart();
}

/// Opens the latest release page (release notes) in the system browser.
#[tauri::command]
pub fn keep_update_open_notes(config: State<'_, UpdaterConfig>) -> Result<(), String> {
    crate::open_external_url(&config.releases_url)
}

/// Registers the updater state; call from `Builder::setup`.
pub fn init<R: Runtime>(app: &tauri::App<R>, github_repo: &str) {
    cleanup_previous_update();
    app.manage(UpdaterConfig::github(github_repo));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: &str) -> Manifest {
        Manifest {
            version: version.into(),
            notes_url: None,
            pub_date: None,
            platforms: Default::default(),
        }
    }

    #[test]
    fn compares_semver() {
        assert!(newer(&manifest("0.2.0"), "0.1.9").unwrap());
        assert!(newer(&manifest("v0.1.1"), "0.1.0").unwrap());
        assert!(!newer(&manifest("0.1.0"), "0.1.0").unwrap());
        assert!(!newer(&manifest("0.1.0-rc.1"), "0.1.0").unwrap());
    }

    #[test]
    fn rejects_bad_signature() {
        assert!(verify_signature(b"data", "bm90LWEtc2lnbmF0dXJl", SUITE_UPDATER_PUBKEY).is_err());
    }

    /// Round trip with a real `tauri signer sign` output:
    /// KEEP_UPDATER_TEST_FILE=<file> cargo test -- --ignored signed_by_release_key
    #[test]
    #[ignore]
    fn signed_by_release_key() {
        let file = std::env::var("KEEP_UPDATER_TEST_FILE").unwrap();
        let data = std::fs::read(&file).unwrap();
        let sig = std::fs::read_to_string(format!("{file}.sig")).unwrap();
        verify_signature(&data, &sig, SUITE_UPDATER_PUBKEY).unwrap();
        let mut tampered = data.clone();
        tampered.push(0);
        assert!(verify_signature(&tampered, &sig, SUITE_UPDATER_PUBKEY).is_err());
    }

    #[test]
    fn pubkey_decodes() {
        use base64::Engine;
        let raw = base64::engine::general_purpose::STANDARD
            .decode(SUITE_UPDATER_PUBKEY)
            .unwrap();
        minisign_verify::PublicKey::decode(std::str::from_utf8(&raw).unwrap()).unwrap();
    }
}
