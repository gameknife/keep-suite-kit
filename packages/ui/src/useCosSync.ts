import { useCallback, useEffect, useRef, useState } from "react";
import type { SyncIndicatorState } from "./UtilityCluster";

export interface CosSyncStatus {
  configured: boolean;
  provider: string | null;
  workspace_id: string | null;
  device_id: string | null;
  local_head: string | null;
  remote_head: string | null;
  syncing: boolean;
  last_sync_at: string | null;
  last_push_at: string | null;
  last_pull_at: string | null;
  last_error: string | null;
  conflict: boolean;
  auto_sync_enabled: boolean;
  interval_minutes: number;
  next_sync_at: string | null;
}

export interface CosSyncSetupCreateRequest {
  secret_id: string;
  secret_key: string;
  region: string;
  sync_password: string;
  app_id: string;
  endpoint?: string;
  bucket?: string;
  prefix?: string;
  workspace_id?: string;
  path_style?: boolean;
}

export interface CosSyncSetupCreateResult {
  configured: boolean;
  endpoint: string;
  bucket: string;
  prefix: string;
  workspace_id: string;
  share_code: string;
  status: CosSyncStatus;
}

export interface CosSyncSetupLinkRequest {
  share_code: string;
  sync_password: string;
}

export interface CosSyncSetupLinkResult {
  configured: boolean;
  endpoint: string;
  bucket: string;
  prefix: string;
  workspace_id: string;
  status: CosSyncStatus;
}

export interface CosSyncConnectionTestResult {
  ok: boolean;
  endpoint: string | null;
  message: string;
}

export interface CosSyncReconcileResult {
  ok: boolean;
  message: string;
  status: CosSyncStatus;
}

export interface CosSyncRemotePollResult {
  configured: boolean;
  has_remote_update: boolean;
  remote_head: string | null;
  message: string;
  status: CosSyncStatus;
}

export interface CosSyncAutoPolicyRequest {
  enabled?: boolean;
  interval_minutes?: number;
  startup_delay_seconds?: number;
  change_debounce_seconds?: number;
}

export interface CosSyncApi {
  status: () => Promise<CosSyncStatus>;
  setupCreate: (req: CosSyncSetupCreateRequest) => Promise<CosSyncSetupCreateResult>;
  setupLink: (req: CosSyncSetupLinkRequest) => Promise<CosSyncSetupLinkResult>;
  generateShareCode: (syncPassword: string) => Promise<{ share_code: string }>;
  testConnection: () => Promise<CosSyncConnectionTestResult>;
  reconcile: () => Promise<CosSyncReconcileResult>;
  pollRemoteUpdate: () => Promise<CosSyncRemotePollResult>;
  resolveConflict: (action: "remote_first" | "local_first" | "keep_both") => Promise<{ action: string; status: CosSyncStatus }>;
  setAutoPolicy: (req: CosSyncAutoPolicyRequest) => Promise<{ status: CosSyncStatus }>;
}

export interface UseCosSyncOptions {
  api: CosSyncApi;
  onDataRefreshed?: () => void;
  onOpenSettings?: () => void;
}

export function useCosSync({ api, onDataRefreshed, onOpenSettings }: UseCosSyncOptions) {
  const [status, setStatus] = useState<CosSyncStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string>("");
  const [error, setError] = useState<string>("");
  const [shareCode, setShareCode] = useState<string>("");
  const [hasPendingLocal, setHasPendingLocal] = useState(false);

  const debounceRef = useRef<number | null>(null);
  const onDataRefreshedRef = useRef(onDataRefreshed);
  onDataRefreshedRef.current = onDataRefreshed;

  const refreshStatus = useCallback(async () => {
    try {
      const next = await api.status();
      setStatus(next);
      return next;
    } catch (e) {
      setError(String(e));
      return null;
    }
  }, [api]);

  const reconcileNow = useCallback(async () => {
    setBusy(true);
    setError("");
    try {
      const res = await api.reconcile();
      setStatus(res.status);
      setMessage(res.message);
      if (res.ok) {
        setHasPendingLocal(false);
        onDataRefreshedRef.current?.();
      } else {
        setError(res.message);
      }
      return res;
    } catch (e) {
      const msg = String(e);
      setError(msg);
      return null;
    } finally {
      setBusy(false);
    }
  }, [api]);

  const setupCreate = useCallback(
    async (req: CosSyncSetupCreateRequest) => {
      setBusy(true);
      setError("");
      setMessage("");
      try {
        const res = await api.setupCreate(req);
        setStatus(res.status);
        setShareCode(res.share_code);
        setMessage(`已初始化独立同步通道 ${res.prefix}/${res.workspace_id}`);
        return res;
      } catch (e) {
        setError(String(e));
        return null;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const setupLink = useCallback(
    async (req: CosSyncSetupLinkRequest) => {
      setBusy(true);
      setError("");
      setMessage("");
      try {
        const res = await api.setupLink(req);
        setStatus(res.status);
        setMessage(`已绑定远端同步通道 ${res.prefix}/${res.workspace_id}，正在拉取数据…`);
        const rec = await api.reconcile();
        setStatus(rec.status);
        setMessage(rec.message);
        if (rec.ok) onDataRefreshedRef.current?.();
        return res;
      } catch (e) {
        setError(String(e));
        return null;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const generateShareCode = useCallback(
    async (syncPassword: string) => {
      setBusy(true);
      setError("");
      try {
        const res = await api.generateShareCode(syncPassword);
        setShareCode(res.share_code);
        setMessage("已生成加密配对链接码");
        return res.share_code;
      } catch (e) {
        setError(String(e));
        return null;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const testConnection = useCallback(async () => {
    setBusy(true);
    setError("");
    try {
      const res = await api.testConnection();
      if (res.ok) setMessage(res.message);
      else setError(res.message);
      return res;
    } catch (e) {
      setError(String(e));
      return null;
    } finally {
      setBusy(false);
    }
  }, [api]);

  const resolveConflict = useCallback(
    async (action: "remote_first" | "local_first" | "keep_both") => {
      setBusy(true);
      setError("");
      try {
        const res = await api.resolveConflict(action);
        setStatus(res.status);
        setHasPendingLocal(false);
        setMessage("已完成冲突处理");
        onDataRefreshedRef.current?.();
        return res;
      } catch (e) {
        setError(String(e));
        return null;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const setAutoPolicy = useCallback(
    async (req: CosSyncAutoPolicyRequest) => {
      setBusy(true);
      setError("");
      try {
        const res = await api.setAutoPolicy(req);
        setStatus(res.status);
        setMessage(res.status.auto_sync_enabled ? "已开启自动加密同步" : "已关闭自动同步");
        return res;
      } catch (e) {
        setError(String(e));
        return null;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const markLocalMutation = useCallback(() => {
    setHasPendingLocal(true);
    if (!status?.configured || !status.auto_sync_enabled) return;
    if (debounceRef.current !== null) window.clearTimeout(debounceRef.current);
    debounceRef.current = window.setTimeout(() => {
      debounceRef.current = null;
      void reconcileNow();
    }, 12_000);
  }, [status?.configured, status?.auto_sync_enabled, reconcileNow]);

  useEffect(() => {
    void refreshStatus();
  }, [refreshStatus]);

  useEffect(() => {
    if (!status?.configured || !status.auto_sync_enabled) return;
    const ms = Math.max(1, status.interval_minutes || 5) * 60_000;
    const id = window.setInterval(() => {
      void api.pollRemoteUpdate().then((poll) => {
        if (poll.has_remote_update) {
          void reconcileNow();
        }
      }).catch(() => {});
    }, ms);
    return () => window.clearInterval(id);
  }, [status?.configured, status?.auto_sync_enabled, status?.interval_minutes, api, reconcileNow]);

  const indicatorState: SyncIndicatorState = !status?.configured
    ? "unconfigured"
    : busy || status.syncing
    ? "syncing"
    : status.conflict || status.last_error
    ? "error"
    : hasPendingLocal
    ? "pending"
    : "ok";

  const indicatorTitle = !status?.configured
    ? "未配置 COS 云同步（点击前往设置）"
    : busy || status.syncing
    ? "正在同步加密快照…"
    : status.last_error
    ? `同步异常：${status.last_error}`
    : hasPendingLocal
    ? "本地有未推送变更（点击立即同步）"
    : status.last_sync_at
    ? `COS 已同步 · ${status.last_sync_at}`
    : "COS 同步通道已就绪（点击立即同步）";

  const handleQuickIndicatorClick = useCallback(() => {
    if (!status?.configured) {
      onOpenSettings?.();
      return;
    }
    void reconcileNow();
  }, [status?.configured, onOpenSettings, reconcileNow]);

  return {
    status,
    busy,
    message,
    error,
    shareCode,
    indicatorState,
    indicatorTitle,
    refreshStatus,
    reconcileNow,
    setupCreate,
    setupLink,
    generateShareCode,
    testConnection,
    resolveConflict,
    setAutoPolicy,
    markLocalMutation,
    handleQuickIndicatorClick,
  };
}

export type CosSyncController = ReturnType<typeof useCosSync>;
