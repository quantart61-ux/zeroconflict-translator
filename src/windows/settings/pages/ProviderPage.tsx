import { useEffect, useRef, useState } from "react";
import { Check, ExternalLink, PlugZap } from "lucide-react";
import { Button } from "../../../components/Button";
import { Banner, Card, Field } from "../../../components/Card";
import { Spinner } from "../../../components/Pill";
import { Select } from "../../../components/Select";
import { Toggle } from "../../../components/Toggle";
import { errorMessage } from "../../../i18n";
import { ipc } from "../../../lib/ipc";
import { asCmdError, PROVIDERS } from "../../../lib/types";
import type { ProviderKind } from "../../../lib/types";
import type { PageProps } from "./types";

type Async = { state: "idle" | "loading" | "success" | "error"; text: string };
const IDLE: Async = { state: "idle", text: "" };
/** Providers with a fixed official key page (mirrors `platform::key_page`). */
const KEY_PAGE_PROVIDERS: ProviderKind[] = ["gemini", "deepl", "google_cloud"];

/** Text field that saves on blur / Enter (not on every keystroke). */
function CommitInput({ value, label, placeholder, onCommit }: {
  value: string; label: string; placeholder?: string; onCommit: (v: string) => void;
}) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input className="input input--wide" value={local} aria-label={label} placeholder={placeholder}
      spellCheck={false} autoComplete="off"
      onChange={(e) => setLocal(e.target.value)}
      onBlur={() => local !== value && onCommit(local)}
      onKeyDown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()} />
  );
}

export function ProviderPage({ t, view, update, apply }: PageProps) {
  const s = view.settings;
  const p = s.active_provider;
  const needsKey = p !== "mock";
  const hasKey = !!view.keyStatus[p];
  const [keyInput, setKeyInput] = useState("");
  const [keyOp, setKeyOp] = useState<Async>(IDLE);
  const [test, setTest] = useState<Async>(IDLE);
  const keyRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    setKeyInput("");
    setKeyOp(IDLE);
    setTest(IDLE);
  }, [p]);

  const saveKey = async () => {
    if (!keyInput.trim()) return;
    setKeyOp({ state: "loading", text: "" });
    try {
      const status = await ipc.setApiKey(p, keyInput);
      setKeyInput("");
      apply({ ...view, keyStatus: status });
      setKeyOp({ state: "success", text: t("common.saved") });
      // Confirm right away that the key works, so first-time users don't have to.
      void runTest();
    } catch (e) {
      const err = asCmdError(e);
      setKeyOp({ state: "error", text: errorMessage(t, err.code, err.detail) });
    }
  };

  const clearKey = async () => {
    try {
      const status = await ipc.clearApiKey(p);
      apply({ ...view, keyStatus: status });
      setKeyOp(IDLE);
      setTest(IDLE);
    } catch (e) {
      const err = asCmdError(e);
      setKeyOp({ state: "error", text: errorMessage(t, err.code, err.detail) });
    }
  };

  const runTest = async () => {
    setTest({ state: "loading", text: "" });
    try {
      const out = await ipc.testProvider();
      setTest({ state: "success", text: out });
    } catch (e) {
      const err = asCmdError(e);
      setTest({ state: "error", text: errorMessage(t, err.code, err.detail) });
    }
  };

  const openKeyPage = async () => {
    try {
      await ipc.openKeyPage(p);
      keyRef.current?.focus();
    } catch (e) {
      const err = asCmdError(e);
      setKeyOp({ state: "error", text: errorMessage(t, err.code, err.detail) });
    }
  };

  const hasKeyPage = KEY_PAGE_PROVIDERS.includes(p);
  const getKeyButton = hasKeyPage && (
    <Button variant={hasKey ? "outline" : "primary"} icon={<ExternalLink size={16} strokeWidth={1.5} />}
      onClick={() => void openKeyPage()}>
      {t(p === "gemini" ? "settings.provider.getKey" : "settings.provider.getKeyPaid")}
    </Button>
  );

  const providerOpts = PROVIDERS.map((id) => ({ value: id, label: t(`settings.provider.names.${id}`) }));

  return (
    <>
      {needsKey && !hasKey && (
        <Banner action={p === "gemini" ? undefined : getKeyButton || (
          <Button variant="outline" onClick={() => keyRef.current?.focus()}>
            {t("settings.provider.emptyBannerAction")}</Button>)}>
          {t("settings.provider.emptyBanner")}
        </Banner>
      )}

      {p === "gemini" && !hasKey && (
        <Card title={t("settings.provider.guideTitle")}>
          <ol className="guide-list">
            <li>{t("settings.provider.guide1")}</li>
            <li>{t("settings.provider.guide2")}</li>
            <li>{t("settings.provider.guide3")}</li>
          </ol>
          <div className="key-row">{getKeyButton}</div>
        </Card>
      )}

      <Card title={t("settings.provider.sectionProvider")}>
        <Field label={t("settings.provider.active")}>
          <Select<ProviderKind> label={t("settings.provider.active")} value={p} options={providerOpts}
            onChange={(v) => void update({ active_provider: v })} />
        </Field>
        {p === "gemini" && (
          <Field label={t("settings.provider.model")} hint={t("settings.provider.geminiModelHint")} stack>
            <CommitInput label={t("settings.provider.model")} value={s.provider_models.gemini_model}
              onCommit={(v) => void update({ provider_models: { ...s.provider_models, gemini_model: v } })} />
          </Field>
        )}
        {p === "openai_compatible" && (
          <>
            <Field label={t("settings.provider.endpoint")} hint={t("settings.provider.endpointHint")} stack>
              <CommitInput label={t("settings.provider.endpoint")} value={s.provider_models.openai_endpoint}
                placeholder="https://"
                onCommit={(v) => void update({ provider_models: { ...s.provider_models, openai_endpoint: v } })} />
            </Field>
            <Field label={t("settings.provider.model")} hint={t("settings.provider.openaiModelHint")} stack>
              <CommitInput label={t("settings.provider.model")} value={s.provider_models.openai_model}
                onCommit={(v) => void update({ provider_models: { ...s.provider_models, openai_model: v } })} />
            </Field>
          </>
        )}
        {p === "mock" && <p className="muted-text">{t("settings.provider.mockHint")}</p>}
      </Card>

      {needsKey && (
        <Card title={t("settings.provider.sectionKey")} desc={t("settings.provider.keyHint")}>
          <div className={`status-line${hasKey ? " status-line--success" : ""}`}>
            {hasKey && <Check size={14} strokeWidth={2} aria-hidden />}
            {t(hasKey ? "settings.provider.keySaved" : "settings.provider.keyMissing")}
          </div>
          <div className="key-row">
            <input ref={keyRef} className="input" type="password" value={keyInput}
              placeholder={t("settings.provider.keyPlaceholder")} aria-label={t("settings.provider.sectionKey")}
              autoComplete="off" spellCheck={false}
              onChange={(e) => setKeyInput(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && void saveKey()} />
            <Button variant="primary" onClick={() => void saveKey()}
              disabled={!keyInput.trim() || keyOp.state === "loading"}>
              {keyOp.state === "loading" ? <Spinner /> : t("settings.provider.saveKey")}
            </Button>
            {hasKey && <Button variant="danger" onClick={() => void clearKey()}>{t("settings.provider.clearKey")}</Button>}
            {hasKey && getKeyButton}
          </div>
          {keyOp.state === "error" && <div className="status-line status-line--error">{keyOp.text}</div>}
          {keyOp.state === "success" && <div className="status-line status-line--success">{keyOp.text}</div>}
        </Card>
      )}

      <Card title={t("settings.provider.test")}>
        <div className="key-row">
          <Button variant="outline" icon={test.state === "loading" ? <Spinner /> : <PlugZap size={16} strokeWidth={1.5} />}
            onClick={() => void runTest()} disabled={test.state === "loading" || (needsKey && !hasKey)}>
            {t("settings.provider.test")}
          </Button>
          {test.state === "success" && (
            <span className="status-line status-line--success test-result">
              <Check size={14} strokeWidth={2} aria-hidden />
              {t("settings.provider.testOk")} · <span className="test-result__text">{test.text}</span>
            </span>
          )}
          {test.state === "error" && <span className="status-line status-line--error">{test.text}</span>}
        </div>
      </Card>

      <Card title={t("settings.provider.sectionOutbound")}>
        <Field label={t("settings.provider.autoPaste")}>
          <Toggle label={t("settings.provider.autoPaste")} checked={s.auto_paste_enabled}
            onChange={(v) => void update({ auto_paste_enabled: v })} />
        </Field>
        <Banner>{t("settings.provider.autoPasteWarn")}</Banner>
      </Card>
    </>
  );
}
