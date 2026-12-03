//! Shared Tencent Cloud COS (S3-compatible) end-to-end encrypted sync engine
//! for 知系 · Keep Suite (KeepWise / KeepDesk / KeepPace).
//!
//! Uses Argon2id key derivation + XChaCha20-Poly1305 AEAD + BLAKE3 integrity hashing
//! + AWS SigV4 signed requests. 100% wire-compatible with KeepWise `kwsync2_` / `kwsync1_`.

use argon2::Argon2;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use chrono::{Duration, SecondsFormat, Utc};
use hmac::{Hmac, Mac};
use rand::rngs::OsRng;
use rand::RngCore;
use reqwest::blocking::Client;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration as StdDuration;
use url::Url;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const SYNC_CONFIG_FILE: &str = "sync_config.json";
pub const SYNC_STATE_FILE: &str = "sync_state.json";
pub const SYNC_PROVIDER: &str = "cos_s3";
const SHARE_CODE_VERSION_V1: u8 = 1;
const SHARE_CODE_VERSION_V2: u8 = 2;
const SNAPSHOT_VERSION: u8 = 1;
const MANIFEST_VERSION: u8 = 1;
const SERVICE_NAME_S3: &str = "s3";
const S3_REQUEST_MAX_ATTEMPTS: u32 = 3;
const S3_REQUEST_RETRY_BASE_MS: u64 = 500;
const SNAPSHOT_RETENTION_COUNT: usize = 5;

/// Product-isolated COS channel descriptor so each suite app owns an independent channel.
#[derive(Debug, Clone, Copy)]
pub struct ChannelProfile {
    pub default_prefix: &'static str,
    pub key_salt_prefix: &'static str,
    pub share_code_prefix: &'static str,
    pub legacy_share_code_prefix: Option<&'static str>,
    pub snapshot_ext: &'static str,
    pub legacy_snapshot_name: Option<&'static str>,
    pub conflict_backup_prefix: &'static str,
}

impl ChannelProfile {
    /// 知衡 KeepWise — 100% byte-for-byte compatible with existing production COS workspaces.
    pub const fn keepwise() -> Self {
        Self {
            default_prefix: "keepwise-sync",
            key_salt_prefix: "keepwise-sync-key",
            share_code_prefix: "kwsync2_",
            legacy_share_code_prefix: Some("kwsync1_"),
            snapshot_ext: "kwsnap",
            legacy_snapshot_name: Some("snapshot-latest.kwsnap"),
            conflict_backup_prefix: "keepwise-conflict",
        }
    }

    /// 知序 KeepDesk — independent channel for desktop workbench `config.json`.
    pub const fn keepdesk() -> Self {
        Self {
            default_prefix: "keepdesk-sync",
            key_salt_prefix: "keepdesk-sync-key",
            share_code_prefix: "kdsksync1_",
            legacy_share_code_prefix: None,
            snapshot_ext: "kdsksnap",
            legacy_snapshot_name: None,
            conflict_backup_prefix: "keepdesk-conflict",
        }
    }

    /// 知律 KeepPace — independent channel for `health.sqlite` (local OAuth excluded).
    pub const fn keeppace() -> Self {
        Self {
            default_prefix: "keeppace-sync",
            key_salt_prefix: "keeppace-sync-key",
            share_code_prefix: "kpcsync1_",
            legacy_share_code_prefix: None,
            snapshot_ext: "kpcsnap",
            legacy_snapshot_name: None,
            conflict_backup_prefix: "keeppace-conflict",
        }
    }

    /// 知脉 KeepFlow — independent channel for `keepflow.sqlite` (GitHub tokens & raw AI logs excluded).
    pub const fn keepflow() -> Self {
        Self {
            default_prefix: "keepflow-sync",
            key_salt_prefix: "keepflow-sync-key",
            share_code_prefix: "kflsync1_",
            legacy_share_code_prefix: None,
            snapshot_ext: "kflsnap",
            legacy_snapshot_name: None,
            conflict_backup_prefix: "keepflow-conflict",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AttachmentBinary {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct SyncMaterial {
    pub primary_bytes: Vec<u8>,
    pub attachments: Vec<AttachmentBinary>,
}

/// Application-supplied storage adapter bridging local files/SQLite to `SyncEngine`.
pub trait SyncPayloadAdapter {
    fn sync_dir(&self, create: bool) -> Result<PathBuf, String>;
    fn read_local(&self) -> Result<SyncMaterial, String>;
    fn write_local(&self, material: &SyncMaterial) -> Result<(), String>;
    fn merge_materials(
        &self,
        remote: &SyncMaterial,
        local: &SyncMaterial,
    ) -> Result<SyncMaterial, String>;
    fn backup_local_for_conflict(&self, prefix: &str) -> Result<PathBuf, String>;
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub(crate) struct SyncAutoPolicy {
    pub enabled: bool,
    pub interval_minutes: u32,
    pub startup_delay_seconds: u32,
    pub change_debounce_seconds: u32,
}

impl Default for SyncAutoPolicy {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_minutes: 5,
            startup_delay_seconds: 5,
            change_debounce_seconds: 15,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct PersistedSyncConfig {
    pub provider: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub workspace_id: String,
    pub access_key_id: String,
    pub secret_key: String,
    #[serde(default)]
    pub app_id: Option<String>,
    #[serde(default)]
    pub session_token: Option<String>,
    pub path_style: bool,
    #[serde(default)]
    pub sync_key_b64: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub auto_policy: SyncAutoPolicy,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct PersistedSyncState {
    pub device_id: String,
    pub local_head: Option<String>,
    pub remote_head: Option<String>,
    pub syncing: bool,
    pub last_sync_at: Option<String>,
    pub last_push_at: Option<String>,
    pub last_pull_at: Option<String>,
    pub last_error: Option<String>,
    pub conflict: bool,
    pub next_sync_at: Option<String>,
    #[serde(default)]
    pub last_synced_hash: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ShareCodePayload {
    pub provider: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub workspace_id: String,
    pub access_key_id: String,
    pub secret_key: String,
    pub app_id: Option<String>,
    pub session_token: Option<String>,
    pub path_style: bool,
    pub issued_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ShareCodeEnvelope {
    pub v: u8,
    pub salt: String,
    pub nonce: String,
    pub cipher: String,
    pub checksum: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SyncManifest {
    pub version: u8,
    pub provider: String,
    pub workspace_id: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SyncHeadRef {
    pub snapshot_id: Option<String>,
    pub parent_snapshot_id: Option<String>,
    pub updated_at: String,
    pub device_id: Option<String>,
    #[serde(default)]
    pub snapshot_plain_hash: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SnapshotRuleFile {
    pub name: String,
    pub content_b64: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SnapshotPlainBundle {
    pub created_at: String,
    pub db_content_b64: String,
    pub rules: Vec<SnapshotRuleFile>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SnapshotEnvelope {
    pub v: u8,
    #[serde(default)]
    pub snapshot_id: Option<String>,
    pub created_at: String,
    pub parent_snapshot_id: Option<String>,
    pub device_id: String,
    pub nonce: String,
    pub cipher: String,
    pub checksum: String,
    pub plain_hash: String,
}

#[derive(Debug, Clone)]
pub struct SnapshotBuildResult {
    pub bytes: Vec<u8>,
    pub plain_hash: String,
}

#[derive(Debug)]
pub(crate) struct S3Response {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct S3Target {
    pub url: String,
    pub host: String,
    pub canonical_uri: String,
}

#[derive(Debug, Clone)]
pub struct RemoteSnapshotObject {
    pub key: String,
    pub last_modified: String,
}

pub(crate) struct S3Client<'a> {
    pub cfg: &'a PersistedSyncConfig,
    pub client: Client,
}

#[derive(Debug, Deserialize)]
pub struct SyncSetupCreateRequest {
    pub secret_id: Option<String>,
    pub secret_key: Option<String>,
    pub region: Option<String>,
    pub sync_password: Option<String>,
    pub app_id: Option<String>,
    pub endpoint: Option<String>,
    pub bucket: Option<String>,
    pub prefix: Option<String>,
    pub workspace_id: Option<String>,
    pub path_style: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SyncSetupLinkRequest {
    pub share_code: Option<String>,
    pub sync_password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncShareCodeGenerateRequest {
    pub sync_password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncShareCodeParseRequest {
    pub share_code: Option<String>,
    pub sync_password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncResolveConflictRequest {
    pub action: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncSetAutoPolicyRequest {
    pub enabled: Option<bool>,
    pub interval_minutes: Option<u32>,
    pub startup_delay_seconds: Option<u32>,
    pub change_debounce_seconds: Option<u32>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SyncStatus {
    pub configured: bool,
    pub provider: Option<String>,
    pub workspace_id: Option<String>,
    pub device_id: Option<String>,
    pub local_head: Option<String>,
    pub remote_head: Option<String>,
    pub syncing: bool,
    pub last_sync_at: Option<String>,
    pub last_push_at: Option<String>,
    pub last_pull_at: Option<String>,
    pub last_error: Option<String>,
    pub conflict: bool,
    pub auto_sync_enabled: bool,
    pub interval_minutes: u32,
    pub next_sync_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SyncSetupCreateResult {
    pub configured: bool,
    pub endpoint: String,
    pub bucket: String,
    pub prefix: String,
    pub workspace_id: String,
    pub share_code: String,
    pub status: SyncStatus,
}

#[derive(Debug, Serialize)]
pub struct SyncSetupLinkResult {
    pub configured: bool,
    pub endpoint: String,
    pub bucket: String,
    pub prefix: String,
    pub workspace_id: String,
    pub status: SyncStatus,
}

#[derive(Debug, Serialize)]
pub struct SyncShareCodeResult {
    pub share_code: String,
}

#[derive(Debug, Serialize)]
pub struct SyncShareCodeParseResult {
    pub provider: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub workspace_id: String,
    pub access_key_id: String,
    pub app_id: Option<String>,
    pub path_style: bool,
}

#[derive(Debug, Serialize)]
pub struct SyncConnectionTestResult {
    pub ok: bool,
    pub endpoint: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SyncReconcileResult {
    pub ok: bool,
    pub message: String,
    pub status: SyncStatus,
}

#[derive(Debug, Serialize)]
pub struct SyncResolveConflictResult {
    pub action: String,
    pub status: SyncStatus,
}

#[derive(Debug, Serialize)]
pub struct SyncAutoPolicyResult {
    pub status: SyncStatus,
}

#[derive(Debug, Serialize)]
pub struct SyncRemotePollResult {
    pub configured: bool,
    pub has_remote_update: bool,
    pub remote_head: Option<String>,
    pub message: String,
    pub status: SyncStatus,
}

mod config_store;
mod crypto;
mod engine;
mod reconcile;
mod s3;
mod signing;
mod snapshot;
mod workspace;

#[cfg(test)]
mod tests;

pub use crypto::{
    decrypt_blob_bytes, decrypt_share_payload, derive_workspace_sync_key, encrypt_blob_bytes,
    encrypt_share_payload,
};
pub use engine::SyncEngine;
pub use s3::{now_iso, parse_list_objects_snapshot_entries, xml_first_tag_text};
pub use signing::encode_rfc3986;
pub use snapshot::{build_snapshot_bytes, compute_material_hash, parse_snapshot_bytes_for_ref};
