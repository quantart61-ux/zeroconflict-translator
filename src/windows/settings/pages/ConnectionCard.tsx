import { useRef, useState } from "react";
import { ArrowDown, ArrowUp, Check, ExternalLink, PlugZap, Trash2 } from "lucide-react";
import { Button } from "../../../components/Button";
import { Banner, Field } from "../../../components/Card";
import { Spinner } from "../../../components/Pill";
import { Select } from "../../../components/Select";
import { Toggle } from "../../../components/Toggle";
import { errorMessage } from "../../../i18n";
import type { TFunction } from "../../../i18n";
import { ipc } from "../../../lib/ipc";
import { formatClock, isLocalEndpoint, withKind } from "../../../lib/connections";
import { asCmdError, PROVIDERS } from "../../../lib/types";
import type { Connection, ConnectionState, ProviderKind, SettingsView } from "../../../lib/types";
import { CommitInput } from "./CommitInput";

type Async = { state: "idle" | "loading" | "success" | "error"; text: string; ms?: number; slow?: boolean };
const IDLE: Async = { state: "idle", text: "" };
/** Providers with a fixed official key page (mirrors `platform::key_page`). */
const KEY_PAGE_PROVIDERS: ProviderKind[] = ["gemini", "deepl", "google_cloud"];

interface Props {
  t: TFunction;
  ui: string;
  conn: Connection;
  index: number;
  total: number;
  st: ConnectionState | undefined;
  onChange: (next: Connection) => void;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
  onView: (v: SettingsView) => void;
}

export function ConnectionCard({ t, ui, conn, index, total, st, onChange, onMove, onRemove, onView }: Props) {
  const [keyInput, setKeyInput] = useState("");
  const [keyOp, setKeyOp] = useState<Async>(IDLE);
  const [test, setTest] = useState<Async>(IDLE);
  const keyRef = useRef<HTMLInputElement>(null);
  const k = conn.kind;
  const hasKey = !!st?.hasKey;
  const keyOptional = !!st?.keyOptional || (k === "openai_compatible" && isLocalEndpoint(conn.endpoint));
  const canHoldKey = k !== "mock";
  const fail = (e: unknown, set: (a: Async) => void) => {
    const err = asCmdError(e);
    set({ state: "error", text: errorMessage(t, err.code, err.detail) });
  };

  const runTest = async () => {
    setTest({ state: "loading", text: "" });
    try {
      const r = await ipc.testProvider(conn.id);
      setTest({ state: "success", text: r.text, ms: r.ms, slow: r.slow });
    } catch (e) {
      fail(e, setTest);
    }
  };

  const saveKey = async () => {
    if (!keyInput.trim()) return;
    setKeyOp({ state: "loading", text: "" });
    try {
      onView(await ipc.setApiKey(conn.id, keyInput));
      setKeyInput("");
      setKeyOp({ state: "success", text: t("common.saved") });
      // Confirm right away that the key works, so first-time users don't have to.
      void runTest();
    } catch (e) {
      fail(e, setKeyOp);
    }
  };

  const clearKey = async () => {
    try {
      onView(await ipc.clearApiKey(conn.id));
      setKeyOp(IDLE);
      setTest(IDLE);
    } catch (e) {
      fail(e, setKeyOp);
    }
  };

  const openKeyPage = async () => {
    try {
      await ipc.openKeyPage(k);
      keyRef.current?.focus();
    } catch (e) {
      fail(e, setKeyOp);
    }
  };

  // Status: disabled, working, or the problem (with the quota left today).
  const health = st?.health;
  const usage = st?.usage;
  const statusText = !conn.enabled
    ? t("settings.provider.disabled")
    : !health || health.level === "ok"
      ? t("settings.provider.ready")
      : t(`health.${health.code}`, { detail: health.detail ?? "" });
  const statusTone = !conn.enabled ? "" : !health || health.level === "ok" ? " status-line--success"
    : health.level === "error" ? " status-line--error" : " status-line--warning";
  const resetAt = usage ? formatClock(usage.resetsAtMs, ui) : "";
  const usageText = !usage || k === "mock" ? ""
    : usage.remaining !== null
      ? t("settings.provider.usage", { used: usage.used, limit: usage.limit, left: usage.remaining, time: resetAt })
      : t("settings.provider.usageNoLimit", { used: usage.used });

  const kindOpts = PROVIDERS.map((id) => ({ value: id, label: t(`settings.provider.names.${id}`) }));
  const role = index === 0 ? t("settings.provider.rolePrimary") : t("settings.provider.roleBackup", { n: index });

  return (
    <div className={`conn${conn.enabled ? "" : " conn--off"}`}>
      <div className="conn__head">
        <span className="conn__index">#{index + 1}</span>
        <div className="conn__name">
          <CommitInput label={t("settings.provider.label")} value={conn.label} placeholder={t("settings.provider.label")}
            onCommit={(v) => onChange({ ...conn, label: v })} />
        </div>
        <span className="conn__role">{role}</span>
        <Toggle label={t("settings.provider.enabled")} checked={conn.enabled}
          onChange={(v) => onChange({ ...conn, enabled: v })} />
        <Button variant="ghost" aria-label={t("settings.provider.moveUp")} title={t("settings.provider.moveUp")}
          disabled={index === 0} onClick={() => onMove(-1)} icon={<ArrowUp size={16} strokeWidth={1.5} />} />
        <Button variant="ghost" aria-label={t("settings.provider.moveDown")} title={t("settings.provider.moveDown")}
          disabled={index === total - 1} onClick={() => onMove(1)} icon={<ArrowDown size={16} strokeWidth={1.5} />} />
        <Button variant="ghost" aria-label={t("settings.provider.remove")} title={t("settings.provider.remove")}
          disabled={total <= 1} onClick={onRemove} icon={<Trash2 size={16} strokeWidth={1.5} />} />
      </div>

      <div className={`status-line conn__status${statusTone}`}>
        {statusText}{usageText && <span className="conn__usage"> · {usageText}</span>}
      </div>

      <Field label={t("settings.provider.active")}>
        <Select<ProviderKind> label={t("settings.provider.active")} value={k} options={kindOpts}
          onChange={(v) => v !== k && onChange(withKind(conn, v))} />
      </Field>
      {k === "openai_compatible" && (
        <Field label={t("settings.provider.endpoint")} hint={t("settings.provider.endpointHint")} stack>
          <CommitInput label={t("settings.provider.endpoint")} value={conn.endpoint} placeholder="https://"
            onCommit={(v) => onChange({ ...conn, endpoint: v })} />
        </Field>
      )}
      {(k === "gemini" || k === "openai_compatible") && (
        <Field label={t("settings.provider.model")} stack
          hint={t(k === "gemini" ? "settings.provider.geminiModelHint"
            : keyOptional ? "settings.provider.omniModelHint" : "settings.provider.openaiModelHint")}>
          <CommitInput label={t("settings.provider.model")} value={conn.model}
            onCommit={(v) => onChange({ ...conn, model: v })} />
        </Field>
      )}
      {k !== "mock" && (
        <Field label={t("settings.provider.dailyLimit")} hint={t("settings.provider.dailyLimitHint")} stack>
          <CommitInput label={t("settings.provider.dailyLimit")} type="number" value={String(conn.daily_limit)}
            onCommit={(v) => onChange({ ...conn, daily_limit: Math.max(0, Math.floor(Number(v) || 0)) })} />
        </Field>
      )}
      {k === "mock" && <p className="muted-text">{t("settings.provider.mockHint")}</p>}

      {canHoldKey && (
        <>
          <div className={`status-line${hasKey ? " status-line--success" : ""}`}>
            {hasKey && <Check size={14} strokeWidth={2} aria-hidden />}
            {t(hasKey ? "settings.provider.keySaved" : keyOptional ? "settings.provider.keyOptional" : "settings.provider.keyMissing")}
          </div>
          <div className="key-row">
            <input ref={keyRef} className="input" type="password" value={keyInput}
              placeholder={t("settings.provider.keyPlaceholder")} aria-label={t("settings.provider.sectionKey")}
              autoComplete="off" spellCheck={false}
              onChange={(e) => setKeyInput(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && void saveKey()} />
            <Button variant={hasKey || keyOptional ? "outline" : "primary"} onClick={() => void saveKey()}
              disabled={!keyInput.trim() || keyOp.state === "loading"}>
              {keyOp.state === "loading" ? <Spinner /> : t("settings.provider.saveKey")}
            </Button>
            {hasKey && <Button variant="danger" onClick={() => void clearKey()}>{t("settings.provider.clearKey")}</Button>}
            {KEY_PAGE_PROVIDERS.includes(k) && (
              <Button variant="outline" icon={<ExternalLink size={16} strokeWidth={1.5} />} onClick={() => void openKeyPage()}>
                {t(k === "gemini" ? "settings.provider.getKey" : "settings.provider.getKeyPaid")}
              </Button>
            )}
          </div>
          {keyOp.state === "error" && <div className="status-line status-line--error">{keyOp.text}</div>}
          {keyOp.state === "success" && <div className="status-line status-line--success">{keyOp.text}</div>}
        </>
      )}

      <div className="key-row">
        <Button variant="outline" icon={test.state === "loading" ? <Spinner /> : <PlugZap size={16} strokeWidth={1.5} />}
          onClick={() => void runTest()} disabled={test.state === "loading" || (canHoldKey && !hasKey && !keyOptional)}>
          {t("settings.provider.test")}
        </Button>
        {test.state === "success" && (
          <span className="status-line status-line--success test-result">
            <Check size={14} strokeWidth={2} aria-hidden />
            {t("settings.provider.testOk")}
            {test.ms !== undefined && <> · {t("settings.provider.testTime", { s: (test.ms / 1000).toFixed(1) })}</>}
            {" · "}<span className="test-result__text">{test.text}</span>
          </span>
        )}
        {test.state === "error" && <span className="status-line status-line--error">{test.text}</span>}
      </div>
      {test.state === "success" && test.slow && (
        <Banner tone="warning">{t("settings.provider.testSlow", { s: (test.ms! / 1000).toFixed(1) })}</Banner>
      )}
    </div>
  );
}
