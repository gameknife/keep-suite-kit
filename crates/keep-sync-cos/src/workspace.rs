use super::s3::{is_no_such_bucket_error_text, now_iso};
use super::*;

pub(crate) fn workspace_root_prefix(profile: ChannelProfile, cfg: &PersistedSyncConfig) -> String {
    let prefix = cfg.prefix.trim().trim_matches('/');
    let default_prefix = profile.default_prefix;
    if prefix.is_empty() {
        return format!("{default_prefix}/{}", cfg.workspace_id.trim());
    }
    if prefix.starts_with(default_prefix) {
        format!("{}/{}", prefix, cfg.workspace_id.trim())
    } else {
        format!("{}/{default_prefix}/{}", prefix, cfg.workspace_id.trim())
    }
}

pub(crate) fn manifest_key(profile: ChannelProfile, cfg: &PersistedSyncConfig) -> String {
    format!("{}/manifest.json", workspace_root_prefix(profile, cfg))
}

pub(crate) fn head_key(profile: ChannelProfile, cfg: &PersistedSyncConfig) -> String {
    format!("{}/refs/head.json", workspace_root_prefix(profile, cfg))
}

pub(crate) fn snapshot_key(
    profile: ChannelProfile,
    cfg: &PersistedSyncConfig,
    snapshot_id: &str,
) -> String {
    format!(
        "{}/snapshots/{}.{}",
        workspace_root_prefix(profile, cfg),
        snapshot_id.trim(),
        profile.snapshot_ext
    )
}

pub(crate) fn legacy_snapshot_key(
    profile: ChannelProfile,
    cfg: &PersistedSyncConfig,
) -> Option<String> {
    profile.legacy_snapshot_name.map(|name| {
        format!(
            "{}/snapshots/{}",
            workspace_root_prefix(profile, cfg),
            name
        )
    })
}

pub(crate) fn snapshots_prefix(profile: ChannelProfile, cfg: &PersistedSyncConfig) -> String {
    format!("{}/snapshots/", workspace_root_prefix(profile, cfg))
}

pub(crate) fn read_remote_head(
    profile: ChannelProfile,
    client: &S3Client,
    cfg: &PersistedSyncConfig,
) -> Result<Option<SyncHeadRef>, String> {
    let key = head_key(profile, cfg);
    let raw = match client.get_object_optional(&key)? {
        Some(v) => v,
        None => return Ok(None),
    };
    let head = serde_json::from_slice::<SyncHeadRef>(&raw)
        .map_err(|e| format!("解析远端 head 失败: {e}"))?;
    Ok(Some(head))
}

pub(crate) fn write_remote_head(
    profile: ChannelProfile,
    client: &S3Client,
    cfg: &PersistedSyncConfig,
    head: &SyncHeadRef,
) -> Result<(), String> {
    let key = head_key(profile, cfg);
    let body = serde_json::to_vec_pretty(head).map_err(|e| format!("序列化 head 失败: {e}"))?;
    client.put_object(&key, &body, Some("application/json"))
}

pub(crate) fn ensure_workspace_initialized(
    profile: ChannelProfile,
    client: &S3Client,
    cfg: &PersistedSyncConfig,
) -> Result<(), String> {
    let manifest_k = manifest_key(profile, cfg);
    if client.get_object_optional(&manifest_k)?.is_none() {
        let manifest = SyncManifest {
            version: MANIFEST_VERSION,
            provider: SYNC_PROVIDER.to_string(),
            workspace_id: cfg.workspace_id.clone(),
            created_at: now_iso(),
        };
        let body = serde_json::to_vec_pretty(&manifest)
            .map_err(|e| format!("序列化 manifest 失败: {e}"))?;
        if let Err(err) = client.put_object(&manifest_k, &body, Some("application/json")) {
            if is_no_such_bucket_error_text(&err) {
                client.put_bucket_if_missing()?;
                client.put_object(&manifest_k, &body, Some("application/json"))?;
            } else {
                return Err(err);
            }
        }
    }

    let head_k = head_key(profile, cfg);
    if client.get_object_optional(&head_k)?.is_none() {
        let head = SyncHeadRef {
            snapshot_id: None,
            parent_snapshot_id: None,
            updated_at: now_iso(),
            device_id: None,
            snapshot_plain_hash: None,
        };
        write_remote_head(profile, client, cfg, &head)?;
    }
    Ok(())
}

pub(crate) fn ensure_workspace_exists(
    profile: ChannelProfile,
    client: &S3Client,
    cfg: &PersistedSyncConfig,
) -> Result<(), String> {
    let manifest_k = manifest_key(profile, cfg);
    if client.get_object_optional(&manifest_k)?.is_none() {
        return Err("远端同步库不存在，请确认链接码或先在首台设备创建同步库".to_string());
    }
    Ok(())
}
