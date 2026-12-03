use super::*;

fn sample_payload(prefix: &str, bucket: &str) -> ShareCodePayload {
    ShareCodePayload {
        provider: SYNC_PROVIDER.to_string(),
        endpoint: "https://cos.ap-shanghai.myqcloud.com".to_string(),
        region: "ap-shanghai".to_string(),
        bucket: bucket.to_string(),
        prefix: prefix.to_string(),
        workspace_id: "ws-1".to_string(),
        access_key_id: "AKIDEXAMPLE".to_string(),
        secret_key: "SECRETEXAMPLE".to_string(),
        app_id: Some("1234567890".to_string()),
        session_token: None,
        path_style: true,
        issued_at: now_iso(),
    }
}

#[test]
fn keepwise_share_code_roundtrip_and_prefix_compat() {
    let profile = ChannelProfile::keepwise();
    let payload = sample_payload("keepwise-sync", "keepwise-sync-ap-shanghai-1234567890");
    let code = encrypt_share_payload(profile, "pass-123", &payload).expect("encrypt");
    assert!(code.starts_with("kwsync2_"));
    let decoded = decrypt_share_payload(profile, "pass-123", &code).expect("decrypt");
    assert_eq!(decoded.endpoint, payload.endpoint);
    assert_eq!(decoded.bucket, payload.bucket);
    assert_eq!(decoded.secret_key, payload.secret_key);
}

#[test]
fn cross_channel_share_code_must_be_rejected() {
    let desk = ChannelProfile::keepdesk();
    let pace = ChannelProfile::keeppace();
    let wise = ChannelProfile::keepwise();

    let desk_code = encrypt_share_payload(
        desk,
        "pass-desk",
        &sample_payload("keepdesk-sync", "keepdesk-sync-ap-shanghai-123"),
    )
    .expect("desk encrypt");
    assert!(desk_code.starts_with("kdsksync1_"));
    assert!(decrypt_share_payload(pace, "pass-desk", &desk_code).is_err());
    assert!(decrypt_share_payload(wise, "pass-desk", &desk_code).is_err());

    let pace_code = encrypt_share_payload(
        pace,
        "pass-pace",
        &sample_payload("keeppace-sync", "keeppace-sync-ap-shanghai-123"),
    )
    .expect("pace encrypt");
    assert!(pace_code.starts_with("kpcsync1_"));
    assert!(decrypt_share_payload(desk, "pass-pace", &pace_code).is_err());
    let decoded_pace = decrypt_share_payload(pace, "pass-pace", &pace_code).expect("pace decrypt");
    assert_eq!(decoded_pace.prefix, "keeppace-sync");
}

#[test]
fn share_code_wrong_password_should_fail() {
    let profile = ChannelProfile::keepwise();
    let payload = sample_payload("keepwise-sync", "keepwise-sync-ap-shanghai-1234567890");
    let code = encrypt_share_payload(profile, "pass-123", &payload).expect("encrypt");
    let err = decrypt_share_payload(profile, "pass-456", &code).expect_err("must fail");
    assert!(err.contains("同步密码错误") || err.contains("损坏"));
}

#[test]
fn snapshot_roundtrip_and_key_isolation() {
    let key_wise = derive_workspace_sync_key(ChannelProfile::keepwise(), "sync-pass", "ws-1")
        .expect("derive wise");
    let key_pace = derive_workspace_sync_key(ChannelProfile::keeppace(), "sync-pass", "ws-1")
        .expect("derive pace");
    // Same password + workspace_id yields distinct keys across products!
    assert_ne!(key_wise, key_pace);

    let material = SyncMaterial {
        primary_bytes: b"db-bytes".to_vec(),
        attachments: vec![AttachmentBinary {
            name: "merchant_map.csv".to_string(),
            bytes: b"a,b,c".to_vec(),
        }],
    };
    let snap = build_snapshot_bytes(&material, &key_wise, "snap-test", None, "device-a")
        .expect("build snapshot");
    let decoded = parse_snapshot_bytes_for_ref(
        &snap.bytes,
        &key_wise,
        Some("snap-test"),
        None,
        Some(&snap.plain_hash),
    )
    .expect("parse snapshot");
    assert_eq!(decoded.primary_bytes, material.primary_bytes);
    assert_eq!(decoded.attachments.len(), 1);
    assert_eq!(decoded.attachments[0].name, "merchant_map.csv");
}

#[test]
fn encode_rfc3986_should_escape_slash_in_query() {
    assert_eq!(encode_rfc3986("a/b"), "a%2Fb");
}

#[test]
fn parse_list_objects_snapshot_entries_supports_custom_ext() {
    let xml = r#"
        <ListBucketResult>
          <IsTruncated>false</IsTruncated>
          <Contents>
            <Key>keeppace-sync/ws/snapshots/snap-a.kpcsnap</Key>
            <LastModified>2026-11-30T10:00:00.000Z</LastModified>
          </Contents>
          <Contents>
            <Key>keeppace-sync/ws/refs/head.json</Key>
            <LastModified>2026-11-30T10:01:00.000Z</LastModified>
          </Contents>
          <Contents>
            <Key>keeppace-sync/ws/snapshots/snap-b.kpcsnap</Key>
            <LastModified>2026-11-30T10:02:00.000Z</LastModified>
          </Contents>
        </ListBucketResult>
    "#;
    let entries = parse_list_objects_snapshot_entries(xml, "kpcsnap");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].key, "keeppace-sync/ws/snapshots/snap-a.kpcsnap");
    assert_eq!(entries[1].last_modified, "2026-11-30T10:02:00.000Z");
    assert_eq!(
        xml_first_tag_text(xml, "IsTruncated").as_deref(),
        Some("false")
    );
}

struct DummyAdapter {
    dir: PathBuf,
}

impl SyncPayloadAdapter for DummyAdapter {
    fn sync_dir(&self, create: bool) -> Result<PathBuf, String> {
        if create {
            fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        }
        Ok(self.dir.clone())
    }

    fn read_local(&self) -> Result<SyncMaterial, String> {
        Ok(SyncMaterial {
            primary_bytes: Vec::new(),
            attachments: Vec::new(),
        })
    }

    fn write_local(&self, _material: &SyncMaterial) -> Result<(), String> {
        Ok(())
    }

    fn merge_materials(
        &self,
        remote: &SyncMaterial,
        _local: &SyncMaterial,
    ) -> Result<SyncMaterial, String> {
        Ok(remote.clone())
    }

    fn backup_local_for_conflict(&self, _prefix: &str) -> Result<PathBuf, String> {
        Ok(self.dir.join("backup.db"))
    }
}

#[test]
fn stale_disk_syncing_flag_is_auto_healed_on_status() {
    let dir = std::env::temp_dir().join(format!("keep-sync-heal-{}", Uuid::new_v4().simple()));
    fs::create_dir_all(&dir).expect("mkdir");

    let cfg = PersistedSyncConfig {
        provider: SYNC_PROVIDER.to_string(),
        endpoint: "https://cos.ap-shanghai.myqcloud.com".to_string(),
        region: "ap-shanghai".to_string(),
        bucket: "keepwise-sync-ap-shanghai-123".to_string(),
        prefix: "keepwise-sync".to_string(),
        workspace_id: "ws-heal".to_string(),
        access_key_id: "AKID".to_string(),
        secret_key: "SECRET".to_string(),
        app_id: Some("123".to_string()),
        session_token: None,
        path_style: false,
        sync_key_b64: URL_SAFE_NO_PAD.encode([7_u8; 32]),
        created_at: now_iso(),
        updated_at: now_iso(),
        auto_policy: SyncAutoPolicy::default(),
    };
    let mut stale_state = config_store::default_state("dev-1".to_string());
    stale_state.syncing = true;

    let adapter = DummyAdapter { dir: dir.clone() };
    config_store::save_sync_config(&adapter, &cfg).expect("save cfg");
    config_store::save_sync_state(&adapter, &stale_state).expect("save stale state");

    let engine = SyncEngine::new(ChannelProfile::keepwise(), adapter);
    let status = engine.status().expect("status");
    assert!(status.configured);
    assert!(
        !status.syncing,
        "stale disk syncing=true must be healed to false when no in-process sync is active"
    );

    // Verify disk file was healed as well
    let reloaded = config_store::load_sync_state(&DummyAdapter { dir: dir.clone() })
        .expect("reload")
        .expect("state exists");
    assert!(!reloaded.syncing);

    // Verify in-process guard reports syncing=true while held, blocks double acquire, and releases on drop
    let canonical = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
    {
        let _guard = engine::SyncDirGuard::try_acquire(canonical.clone()).expect("first acquire");
        assert!(engine::SyncDirGuard::try_acquire(canonical.clone()).is_none());
        let active_status = engine.status().expect("active status");
        assert!(active_status.syncing);
    }
    let after_status = engine.status().expect("after status");
    assert!(!after_status.syncing);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn encrypted_blob_roundtrip_and_wrong_key_rejected() {
    let key = [19_u8; 32];
    let other_key = [20_u8; 32];
    let payload = b"hello keepflow encrypted dialogue";
    let enc = encrypt_blob_bytes(&key, payload).expect("encrypt blob");
    assert_eq!(&enc[..4], b"KSBL");
    let dec = decrypt_blob_bytes(&key, &enc).expect("decrypt blob");
    assert_eq!(dec, payload);
    assert!(decrypt_blob_bytes(&other_key, &enc).is_err());
}
