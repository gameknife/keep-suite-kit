import { useEffect, useState } from "react";
import QRCode from "qrcode";
import { SUITE_APPS, type KeepAppId } from "@keep-suite/brand";
import type { CosSyncController } from "./useCosSync";

export interface CosSyncPanelProps {
  appId: KeepAppId;
  sync: CosSyncController;
  payloadSummary: string;
  excludeSummary: string;
}

export function CosSyncPanel({
  appId,
  sync,
  payloadSummary,
  excludeSummary,
}: CosSyncPanelProps) {
  const meta = SUITE_APPS[appId];
  const [setupMode, setSetupMode] = useState<"create" | "link">("create");
  const [secretId, setSecretId] = useState("");
  const [secretKey, setSecretKey] = useState("");
  const [appIdCos, setAppIdCos] = useState("");
  const [region, setRegion] = useState("ap-shanghai");
  const [bucket, setBucket] = useState("");
  const [syncPassword, setSyncPassword] = useState("");
  const [linkCode, setLinkCode] = useState("");
  const [exportPassword, setExportPassword] = useState("");
  const [qrDataUrl, setQrDataUrl] = useState("");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    let alive = true;
    if (!sync.shareCode) {
      setQrDataUrl("");
      return;
    }
    void QRCode.toDataURL(sync.shareCode, { width: 224, margin: 1 })
      .then((url) => {
        if (alive) setQrDataUrl(url);
      })
      .catch(() => {
        if (alive) setQrDataUrl("");
      });
    return () => {
      alive = false;
    };
  }, [sync.shareCode]);

  const status = sync.status;

  const handleCopyShareCode = async () => {
    if (!sync.shareCode) return;
    try {
      await navigator.clipboard.writeText(sync.shareCode);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // ignore clipboard errors
    }
  };

  return (
    <div className="ks-sync-panel">
      {/* Status Banner */}
      <div className="ks-sync-card">
        <div className="ks-sync-row">
          <div>
            <div className="ks-sync-title">{meta.fullName} · 独立 COS 加密同步通道</div>
            <div className="ks-sync-muted">
              通道前缀 <span className="ks-mono">{meta.cosPrefix}/</span> · XChaCha20-Poly1305 + Argon2 + BLAKE3
            </div>
          </div>
          <span
            className={`ks-sync-badge ${
              status?.configured ? (status.last_error || status.conflict ? "is-warn" : "is-ok") : ""
            }`}
          >
            {status?.configured ? (status.conflict ? "存在冲突" : "已连接") : "未配置"}
          </span>
        </div>

        <div className="ks-sync-muted" style={{ lineHeight: 1.6 }}>
          <div>✓ 同步内容：{payloadSummary}</div>
          <div>✕ 本机隔离：{excludeSummary}</div>
        </div>

        {status?.configured && (
          <>
            <div className="ks-sync-grid">
              <div className="ks-sync-muted">
                工作区：<span className="ks-mono">{status.workspace_id ?? "-"}</span>
              </div>
              <div className="ks-sync-muted">
                最近同步：<span className="ks-mono">{status.last_sync_at ?? "尚未同步"}</span>
              </div>
            </div>

            <div className="ks-sync-row">
              <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                <button
                  type="button"
                  className="ks-btn ks-btn-primary"
                  disabled={sync.busy}
                  onClick={() => void sync.reconcileNow()}
                >
                  {sync.busy ? "同步中…" : "立即同步"}
                </button>
                <button
                  type="button"
                  className="ks-btn"
                  disabled={sync.busy}
                  onClick={() => void sync.testConnection()}
                >
                  测试连接
                </button>
                <button
                  type="button"
                  className="ks-btn"
                  disabled={sync.busy}
                  onClick={() =>
                    void sync.setAutoPolicy({
                      enabled: !status.auto_sync_enabled,
                      interval_minutes: status.interval_minutes || 5,
                    })
                  }
                >
                  自动同步：{status.auto_sync_enabled ? "已开启" : "已关闭"}
                </button>
              </div>
            </div>
          </>
        )}

        {sync.message && (
          <div className="ks-sync-muted" style={{ color: "var(--ks-good-text)" }}>
            {sync.message}
          </div>
        )}
        {sync.error && (
          <div className="ks-sync-muted" style={{ color: "var(--ks-warn-text)" }}>
            {sync.error}
          </div>
        )}
      </div>

      {/* Conflict Arbitration */}
      {status?.conflict && (
        <div className="ks-sync-card" style={{ borderColor: "var(--ks-warn-text)" }}>
          <div className="ks-sync-title" style={{ color: "var(--ks-warn-text)" }}>
            检测到同步冲突，请选择处理方式
          </div>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
            <button
              type="button"
              className="ks-btn"
              disabled={sync.busy}
              onClick={() => void sync.resolveConflict("remote_first")}
            >
              以远端为准覆盖本地
            </button>
            <button
              type="button"
              className="ks-btn"
              disabled={sync.busy}
              onClick={() => void sync.resolveConflict("local_first")}
            >
              以本地为准覆盖远端
            </button>
            <button
              type="button"
              className="ks-btn"
              disabled={sync.busy}
              onClick={() => void sync.resolveConflict("keep_both")}
            >
              备份本地后拉取远端
            </button>
          </div>
        </div>
      )}

      {/* Multi-device Share Code & QR Pairing */}
      {status?.configured && (
        <div className="ks-sync-card">
          <div className="ks-sync-title">多设备配对（导出加密链接码 / 二维码）</div>
          <div className="ks-sync-muted">
            链接码前缀 <span className="ks-mono">{meta.shareCodePrefix}</span>，受同步密码端到端保护。
          </div>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="password"
              className="ks-input"
              placeholder="输入当前同步密码以生成配对码"
              value={exportPassword}
              onChange={(e) => setExportPassword(e.target.value)}
            />
            <button
              type="button"
              className="ks-btn"
              style={{ flexShrink: 0 }}
              disabled={sync.busy || !exportPassword.trim()}
              onClick={() => void sync.generateShareCode(exportPassword)}
            >
              生成配对码
            </button>
          </div>

          {sync.shareCode && (
            <div className="ks-qr-box">
              {qrDataUrl && <img src={qrDataUrl} alt="COS 配对二维码" />}
              <div style={{ minWidth: 0, flex: 1, display: "flex", flexDirection: "column", gap: 8 }}>
                <textarea className="ks-textarea" readOnly value={sync.shareCode} />
                <div>
                  <button type="button" className="ks-btn" onClick={() => void handleCopyShareCode()}>
                    {copied ? "已复制链接码" : "复制加密链接码"}
                  </button>
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Setup or Re-bind Form */}
      <div className="ks-sync-card">
        <div className="ks-sync-row">
          <div className="ks-sync-title">{status?.configured ? "重新配置或绑定其他通道" : "初始化 / 绑定 COS 同步通道"}</div>
          <div className="ks-seg">
            <button
              type="button"
              className={`ks-seg-btn ${setupMode === "create" ? "is-active" : ""}`}
              onClick={() => setSetupMode("create")}
            >
              首台设备创建
            </button>
            <button
              type="button"
              className={`ks-seg-btn ${setupMode === "link" ? "is-active" : ""}`}
              onClick={() => setSetupMode("link")}
            >
              链接码绑定
            </button>
          </div>
        </div>

        {setupMode === "create" ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div className="ks-sync-grid">
              <div className="ks-field">
                <label>腾讯云 SecretId</label>
                <input
                  className="ks-input"
                  value={secretId}
                  onChange={(e) => setSecretId(e.target.value)}
                  placeholder="AKID..."
                />
              </div>
              <div className="ks-field">
                <label>腾讯云 SecretKey</label>
                <input
                  type="password"
                  className="ks-input"
                  value={secretKey}
                  onChange={(e) => setSecretKey(e.target.value)}
                  placeholder="SecretKey"
                />
              </div>
              <div className="ks-field">
                <label>COS AppId</label>
                <input
                  className="ks-input"
                  value={appIdCos}
                  onChange={(e) => setAppIdCos(e.target.value)}
                  placeholder="例如 1250000000"
                />
              </div>
              <div className="ks-field">
                <label>地域 Region</label>
                <input
                  className="ks-input"
                  value={region}
                  onChange={(e) => setRegion(e.target.value)}
                  placeholder="ap-shanghai"
                />
              </div>
              <div className="ks-field">
                <label>Bucket 名称（可选，留空自动推断）</label>
                <input
                  className="ks-input"
                  value={bucket}
                  onChange={(e) => setBucket(e.target.value)}
                  placeholder={`${meta.cosPrefix}-${region}`}
                />
              </div>
              <div className="ks-field">
                <label>端到端加密同步密码</label>
                <input
                  type="password"
                  className="ks-input"
                  value={syncPassword}
                  onChange={(e) => setSyncPassword(e.target.value)}
                  placeholder="用于 Argon2 + XChaCha20 加密"
                />
              </div>
            </div>
            <div>
              <button
                type="button"
                className="ks-btn ks-btn-primary"
                disabled={
                  sync.busy ||
                  !secretId.trim() ||
                  !secretKey.trim() ||
                  !appIdCos.trim() ||
                  !syncPassword.trim()
                }
                onClick={() =>
                  void sync.setupCreate({
                    secret_id: secretId.trim(),
                    secret_key: secretKey.trim(),
                    app_id: appIdCos.trim(),
                    region: region.trim() || "ap-shanghai",
                    bucket: bucket.trim() || undefined,
                    sync_password: syncPassword,
                  })
                }
              >
                {sync.busy ? "初始化中…" : `创建 ${meta.cnName} 独立同步通道`}
              </button>
            </div>
          </div>
        ) : (
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div className="ks-field">
              <label>加密配对链接码（{meta.shareCodePrefix}...）</label>
              <textarea
                className="ks-textarea"
                value={linkCode}
                onChange={(e) => setLinkCode(e.target.value)}
                placeholder={`粘贴由另一台设备生成的 ${meta.shareCodePrefix} 链接码`}
              />
            </div>
            <div className="ks-field">
              <label>同步密码</label>
              <input
                type="password"
                className="ks-input"
                value={syncPassword}
                onChange={(e) => setSyncPassword(e.target.value)}
                placeholder="输入创建同步通道时设置的密码"
              />
            </div>
            <div>
              <button
                type="button"
                className="ks-btn ks-btn-primary"
                disabled={sync.busy || !linkCode.trim() || !syncPassword.trim()}
                onClick={() =>
                  void sync.setupLink({
                    share_code: linkCode.trim(),
                    sync_password: syncPassword,
                  })
                }
              >
                {sync.busy ? "绑定并拉取中…" : "绑定同步通道并立即拉取"}
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
