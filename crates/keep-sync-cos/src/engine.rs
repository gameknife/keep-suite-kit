use super::config_store::*;
use super::crypto::*;
use super::reconcile::*;
use super::s3::now_iso;
use super::snapshot::compute_material_hash;
use super::workspace::*;
use super::*;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

fn active_sync_dirs() -> &'static Mutex<HashSet<PathBuf>> {
    static ACTIVE: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(crate) struct SyncDirGuard {
    dir: PathBuf,
}

impl SyncDirGuard {
    pub(crate) fn try_acquire(dir: PathBuf) -> Option<Self> {
        let mut active = active_sync_dirs()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if active.contains(&dir) {
            return None;
        }
        active.insert(dir.clone());
        Some(Self { dir })
    }
}

impl Drop for SyncDirGuard {
    fn drop(&mut self) {
        let mut active = active_sync_dirs()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        active.remove(&self.dir);
    }
}

fn is_sync_dir_active(dir: &Path) -> bool {
    let active = active_sync_dirs()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    active.contains(dir)
}

fn normalize_sync_dir_key(dir: PathBuf) -> PathBuf {
    fs::canonicalize(&dir).unwrap_or(dir)
}

pub struct SyncEngine<A: SyncPayloadAdapter> {
    profile: ChannelProfile,
    adapter: A,
}

impl<A: SyncPayloadAdapter> SyncEngine<A> {
    pub fn new(profile: ChannelProfile, adapter: A) -> Self {
        Self { profile, adapter }
    }

    fn sync_dir_key(&self, create: bool) -> Result<PathBuf, String> {
        Ok(normalize_sync_dir_key(self.adapter.sync_dir(create)?))
    }

    /// Loads persisted state and automatically heals any stale `syncing: true` left on disk
    /// by a previously interrupted process when no live in-process sync is active.
    fn load_live_state(&self) -> Result<(Option<PersistedSyncState>, bool), String> {
        let key = self.sync_dir_key(false)?;
        let live_syncing = is_sync_dir_active(&key);
        let mut state = load_sync_state(&self.adapter)?;
        if !live_syncing {
            if let Some(ref mut s) = state {
                if s.syncing {
                    s.syncing = false;
                    let _ = save_sync_state(&self.adapter, s);
                }
            }
        }
        Ok((state, live_syncing))
    }

    pub fn setup_create(&self, req: SyncSetupCreateRequest) -> Result<SyncSetupCreateResult, String> {
        let access_key_id = ensure_required_text(req.secret_id, "secret_id")?;
        let secret_key = ensure_required_text(req.secret_key, "secret_key")?;
        let region = ensure_required_text(req.region, "region")?;
        let sync_password = ensure_required_text(req.sync_password, "sync_password")?;
        let app_id = ensure_required_text(req.app_id, "app_id")?;

        let endpoint = req
            .endpoint
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| infer_endpoint(&region));
        let bucket_raw = req
            .bucket
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| infer_bucket(self.profile, &region));
        let bucket = normalize_bucket_for_cos(self.profile, bucket_raw, Some(&app_id));
        let prefix = req
            .prefix
            .map(|v| v.trim().trim_matches('/').to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| infer_prefix(self.profile));
        let workspace_id = req
            .workspace_id
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        let sync_key = derive_workspace_sync_key(self.profile, &sync_password, &workspace_id)?;
        let now = now_iso();
        let cfg = PersistedSyncConfig {
            provider: SYNC_PROVIDER.to_string(),
            endpoint,
            region,
            bucket,
            prefix,
            workspace_id,
            access_key_id,
            secret_key,
            app_id: Some(app_id),
            session_token: None,
            path_style: req.path_style.unwrap_or(false),
            sync_key_b64: URL_SAFE_NO_PAD.encode(sync_key),
            created_at: now.clone(),
            updated_at: now,
            auto_policy: SyncAutoPolicy::default(),
        };

        let client = S3Client::new(&cfg)?;
        client.put_bucket_if_missing()?;
        ensure_workspace_initialized(self.profile, &client, &cfg)?;
        let remote_head = read_remote_head(self.profile, &client, &cfg)?
            .and_then(|h| h.snapshot_id)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        save_sync_config(&self.adapter, &cfg)?;
        let mut state = load_sync_state(&self.adapter)?
            .unwrap_or_else(|| default_state(Uuid::new_v4().to_string()));
        state.syncing = false;
        state.conflict = false;
        state.remote_head = remote_head;
        state.local_head = None;
        state.last_error = None;
        state.last_synced_hash = None;
        state.next_sync_at = None;
        save_sync_state(&self.adapter, &state)?;

        let share_code =
            encrypt_share_payload(self.profile, &sync_password, &to_share_payload(&cfg))?;
        let status = compose_status(Some(&cfg), Some(&state));
        Ok(SyncSetupCreateResult {
            configured: true,
            endpoint: cfg.endpoint,
            bucket: cfg.bucket,
            prefix: cfg.prefix,
            workspace_id: cfg.workspace_id,
            share_code,
            status,
        })
    }

    pub fn share_code_generate(
        &self,
        req: SyncShareCodeGenerateRequest,
    ) -> Result<SyncShareCodeResult, String> {
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let sync_password = ensure_required_text(req.sync_password, "sync_password")?;
        let share_code =
            encrypt_share_payload(self.profile, &sync_password, &to_share_payload(&cfg))?;
        Ok(SyncShareCodeResult { share_code })
    }

    pub fn share_code_parse(
        profile: ChannelProfile,
        req: SyncShareCodeParseRequest,
    ) -> Result<SyncShareCodeParseResult, String> {
        let share_code = ensure_required_text(req.share_code, "share_code")?;
        let sync_password = ensure_required_text(req.sync_password, "sync_password")?;
        let payload = decrypt_share_payload(profile, &sync_password, &share_code)?;
        Ok(SyncShareCodeParseResult {
            provider: payload.provider,
            endpoint: payload.endpoint,
            region: payload.region,
            bucket: payload.bucket,
            prefix: payload.prefix,
            workspace_id: payload.workspace_id,
            access_key_id: payload.access_key_id,
            app_id: payload.app_id,
            path_style: payload.path_style,
        })
    }

    pub fn setup_link(&self, req: SyncSetupLinkRequest) -> Result<SyncSetupLinkResult, String> {
        let share_code = ensure_required_text(req.share_code, "share_code")?;
        let sync_password = ensure_required_text(req.sync_password, "sync_password")?;
        let payload = decrypt_share_payload(self.profile, &sync_password, &share_code)?;
        let sync_key =
            derive_workspace_sync_key(self.profile, &sync_password, &payload.workspace_id)?;
        let now = now_iso();

        let cfg = PersistedSyncConfig {
            provider: payload.provider,
            endpoint: payload.endpoint,
            region: payload.region,
            bucket: normalize_bucket_for_cos(
                self.profile,
                payload.bucket,
                payload.app_id.as_deref(),
            ),
            prefix: payload.prefix,
            workspace_id: payload.workspace_id,
            access_key_id: payload.access_key_id,
            secret_key: payload.secret_key,
            app_id: payload.app_id,
            session_token: payload.session_token,
            path_style: payload.path_style,
            sync_key_b64: URL_SAFE_NO_PAD.encode(sync_key),
            created_at: now.clone(),
            updated_at: now,
            auto_policy: SyncAutoPolicy::default(),
        };

        let client = S3Client::new(&cfg)?;
        client.ensure_bucket_accessible()?;
        ensure_workspace_exists(self.profile, &client, &cfg)?;

        save_sync_config(&self.adapter, &cfg)?;
        let mut state = load_sync_state(&self.adapter)?
            .unwrap_or_else(|| default_state(Uuid::new_v4().to_string()));
        state.syncing = false;
        state.conflict = false;
        state.remote_head = None;
        state.local_head = None;
        state.last_error = None;
        state.last_synced_hash = None;
        state.next_sync_at = None;
        save_sync_state(&self.adapter, &state)?;

        let status = compose_status(Some(&cfg), Some(&state));
        Ok(SyncSetupLinkResult {
            configured: true,
            endpoint: cfg.endpoint,
            bucket: cfg.bucket,
            prefix: cfg.prefix,
            workspace_id: cfg.workspace_id,
            status,
        })
    }

    pub fn test_connection(&self) -> Result<SyncConnectionTestResult, String> {
        let cfg = match load_sync_config(&self.adapter)? {
            Some(v) => v,
            None => {
                return Ok(SyncConnectionTestResult {
                    ok: false,
                    endpoint: None,
                    message: "尚未配置同步".to_string(),
                });
            }
        };

        let client = S3Client::new(&cfg)?;
        match client.ensure_bucket_accessible() {
            Ok(_) => Ok(SyncConnectionTestResult {
                ok: true,
                endpoint: Some(cfg.endpoint),
                message: "连接成功，可访问 COS bucket".to_string(),
            }),
            Err(e) => Ok(SyncConnectionTestResult {
                ok: false,
                endpoint: Some(cfg.endpoint),
                message: e,
            }),
        }
    }

    pub fn status(&self) -> Result<SyncStatus, String> {
        let cfg = load_sync_config(&self.adapter)?;
        let (state, live_syncing) = self.load_live_state()?;
        let mut status = compose_status(cfg.as_ref(), state.as_ref());
        status.syncing = live_syncing;
        Ok(status)
    }

    pub fn poll_remote_update(&self) -> Result<SyncRemotePollResult, String> {
        let cfg = match load_sync_config(&self.adapter)? {
            Some(v) => v,
            None => {
                let status = compose_status(None, None);
                return Ok(SyncRemotePollResult {
                    configured: false,
                    has_remote_update: false,
                    remote_head: None,
                    message: "尚未配置同步".to_string(),
                    status,
                });
            }
        };
        let (state, live_syncing) = self.load_live_state()?;
        let mut status = compose_status(Some(&cfg), state.as_ref());
        status.syncing = live_syncing;
        let local_known_remote = state
            .as_ref()
            .and_then(|s| s.remote_head.clone())
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let remote_head = (|| -> Result<Option<String>, String> {
            let client = S3Client::new(&cfg)?;
            client.ensure_bucket_accessible()?;
            ensure_workspace_exists(self.profile, &client, &cfg)?;
            Ok(read_remote_head(self.profile, &client, &cfg)?
                .and_then(|h| h.snapshot_id)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()))
        })();

        match remote_head {
            Ok(remote_head_id) => {
                let has_remote_update = remote_head_id != local_known_remote;
                Ok(SyncRemotePollResult {
                    configured: true,
                    has_remote_update,
                    remote_head: remote_head_id,
                    message: if has_remote_update {
                        "检测到远端更新".to_string()
                    } else {
                        "远端无更新".to_string()
                    },
                    status,
                })
            }
            Err(err) => Ok(SyncRemotePollResult {
                configured: true,
                has_remote_update: false,
                remote_head: None,
                message: err,
                status,
            }),
        }
    }

    pub fn reconcile(&self) -> Result<SyncReconcileResult, String> {
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let lock_key = self.sync_dir_key(true)?;
        let Some(_sync_guard) = SyncDirGuard::try_acquire(lock_key) else {
            let state = load_sync_state(&self.adapter)?;
            let mut status = compose_status(Some(&cfg), state.as_ref());
            status.syncing = true;
            return Ok(SyncReconcileResult {
                ok: true,
                message: "已有同步任务在执行".to_string(),
                status,
            });
        };

        let mut state = load_sync_state(&self.adapter)?
            .unwrap_or_else(|| default_state(Uuid::new_v4().to_string()));
        // Keep disk state clean (`syncing = false`) so unexpected process exits can never
        // leave a permanent stale lock on disk; live syncing is tracked via `SyncDirGuard`.
        if state.syncing {
            state.syncing = false;
            let _ = save_sync_state(&self.adapter, &state);
        }

        let mut ok = true;
        let message;
        match run_reconcile_impl(self.profile, &self.adapter, &cfg, &mut state) {
            Ok(msg) => {
                message = msg;
                state.last_error = None;
                state.conflict = false;
            }
            Err(e) => {
                ok = false;
                message = e.clone();
                state.last_error = Some(e);
            }
        }

        let now = now_iso();
        state.syncing = false;
        state.last_sync_at = Some(now);
        state.next_sync_at = None;
        save_sync_state(&self.adapter, &state)?;

        let mut status = compose_status(Some(&cfg), Some(&state));
        status.syncing = false;
        Ok(SyncReconcileResult {
            ok,
            message,
            status,
        })
    }

    pub fn resolve_conflict(
        &self,
        req: SyncResolveConflictRequest,
    ) -> Result<SyncResolveConflictResult, String> {
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let mut state = load_sync_state(&self.adapter)?
            .unwrap_or_else(|| default_state(Uuid::new_v4().to_string()));
        let action = ensure_required_text(req.action, "action")?;
        let now = now_iso();
        let client = S3Client::new(&cfg)?;

        match action.as_str() {
            "remote_first" => {
                perform_remote_first_pull(
                    self.profile,
                    &self.adapter,
                    &cfg,
                    &mut state,
                    &client,
                    &now,
                )?;
                state.last_error = None;
                state.conflict = false;
            }
            "local_first" => {
                let material = self.adapter.read_local()?;
                push_local_snapshot(self.profile, &cfg, &mut state, &client, &material, &now)?;
                state.last_synced_hash = Some(compute_material_hash(&material));
                state.last_error = None;
                state.conflict = false;
            }
            "keep_both" => {
                let backup_path = self
                    .adapter
                    .backup_local_for_conflict(self.profile.conflict_backup_prefix)?;
                perform_remote_first_pull(
                    self.profile,
                    &self.adapter,
                    &cfg,
                    &mut state,
                    &client,
                    &now,
                )?;
                state.last_error = Some(format!(
                    "已备份本地冲突文件: {}",
                    backup_path.to_string_lossy()
                ));
                state.conflict = false;
            }
            _ => {
                return Err("action 仅支持 remote_first/local_first/keep_both".to_string());
            }
        }

        state.last_sync_at = Some(now);
        state.next_sync_at = None;
        save_sync_state(&self.adapter, &state)?;
        let status = compose_status(Some(&cfg), Some(&state));
        Ok(SyncResolveConflictResult { action, status })
    }

    pub fn set_auto_policy(
        &self,
        req: SyncSetAutoPolicyRequest,
    ) -> Result<SyncAutoPolicyResult, String> {
        let mut cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        if let Some(enabled) = req.enabled {
            cfg.auto_policy.enabled = enabled;
        }
        if let Some(interval_minutes) = req.interval_minutes {
            if interval_minutes == 0 || interval_minutes > 24 * 60 {
                return Err("interval_minutes 必须在 1-1440 之间".to_string());
            }
            cfg.auto_policy.interval_minutes = interval_minutes;
        }
        if let Some(startup_delay_seconds) = req.startup_delay_seconds {
            if startup_delay_seconds > 3600 {
                return Err("startup_delay_seconds 不能超过 3600".to_string());
            }
            cfg.auto_policy.startup_delay_seconds = startup_delay_seconds;
        }
        if let Some(change_debounce_seconds) = req.change_debounce_seconds {
            if change_debounce_seconds == 0 || change_debounce_seconds > 3600 {
                return Err("change_debounce_seconds 必须在 1-3600 之间".to_string());
            }
            cfg.auto_policy.change_debounce_seconds = change_debounce_seconds;
        }

        cfg.updated_at = now_iso();
        save_sync_config(&self.adapter, &cfg)?;
        let mut state = load_sync_state(&self.adapter)?
            .unwrap_or_else(|| default_state(Uuid::new_v4().to_string()));
        state.next_sync_at = None;
        save_sync_state(&self.adapter, &state)?;

        let status = compose_status(Some(&cfg), Some(&state));
        Ok(SyncAutoPolicyResult { status })
    }

    pub fn is_configured(&self) -> bool {
        load_sync_config(&self.adapter)
            .ok()
            .flatten()
            .is_some()
    }

    fn resolve_blob_object_key(&self, cfg: &PersistedSyncConfig, relative_key: &str) -> Result<String, String> {
        let clean = relative_key.trim().trim_start_matches('/');
        if clean.is_empty() || clean.contains("..") {
            return Err("非法对象路径".to_string());
        }
        Ok(format!("{}/{}", workspace_root_prefix(self.profile, cfg), clean))
    }

    pub fn put_encrypted_blob(&self, relative_key: &str, plaintext: &[u8]) -> Result<(), String> {
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let sync_key = get_sync_key_bytes(&cfg)?;
        let object_key = self.resolve_blob_object_key(&cfg, relative_key)?;
        let encrypted = encrypt_blob_bytes(&sync_key, plaintext)?;
        let client = S3Client::new(&cfg)?;
        client.put_object(&object_key, &encrypted, Some("application/octet-stream"))
    }

    /// Encrypt and upload a batch of blobs under the workspace prefix using bounded parallelism
    /// and a shared HTTP keep-alive connection pool. Returns the list of successfully uploaded relative keys.
    pub fn put_encrypted_blobs_batch(
        &self,
        items: &[(String, Vec<u8>)],
        max_concurrency: usize,
    ) -> Result<(Vec<String>, Vec<String>), String> {
        if items.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let sync_key = get_sync_key_bytes(&cfg)?;
        let client = S3Client::new(&cfg)?;
        let root_prefix = workspace_root_prefix(self.profile, &cfg);

        let workers = max_concurrency.clamp(1, 8).min(items.len());
        let cursor = std::sync::atomic::AtomicUsize::new(0);
        let succeeded = Mutex::new(Vec::<String>::new());
        let errors = Mutex::new(Vec::<String>::new());

        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| loop {
                    let idx = cursor.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if idx >= items.len() {
                        break;
                    }
                    let (ref rel_key, ref plain) = items[idx];
                    let clean = rel_key.trim().trim_start_matches('/');
                    if clean.is_empty() || clean.contains("..") {
                        continue;
                    }
                    let obj_key = format!("{root_prefix}/{clean}");
                    match encrypt_blob_bytes(&sync_key, plain).and_then(|enc| {
                        client.put_object(&obj_key, &enc, Some("application/octet-stream"))
                    }) {
                        Ok(()) => {
                            if let Ok(mut g) = succeeded.lock() {
                                g.push(rel_key.clone());
                            }
                        }
                        Err(e) => {
                            if let Ok(mut g) = errors.lock() {
                                if g.len() < 10 {
                                    g.push(format!("{rel_key}: {e}"));
                                }
                            }
                        }
                    }
                });
            }
        });

        let ok_keys = succeeded.into_inner().unwrap_or_default();
        let err_list = errors.into_inner().unwrap_or_default();
        Ok((ok_keys, err_list))
    }

    pub fn get_encrypted_blob(&self, relative_key: &str) -> Result<Option<Vec<u8>>, String> {
        let cfg = load_sync_config(&self.adapter)?.ok_or_else(|| "尚未配置同步".to_string())?;
        let sync_key = get_sync_key_bytes(&cfg)?;
        let object_key = self.resolve_blob_object_key(&cfg, relative_key)?;
        let client = S3Client::new(&cfg)?;
        let Some(raw) = client.get_object_optional(&object_key)? else {
            return Ok(None);
        };
        let plain = decrypt_blob_bytes(&sync_key, &raw)?;
        Ok(Some(plain))
    }
}
