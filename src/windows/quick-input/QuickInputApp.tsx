import { useEffect, useMemo, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ArrowRight, Check, CircleExclamationPoint } from "lucide-react";
import { Keycap, Spinner } from "../../components/Pill";
import { errorMessage, makeT } from "../../i18n";
import { ipc } from "../../lib/ipc";
import { asCmdError, LANG_BADGE } from "../../lib/types";
import type { FastView, Lang, QuickInputState } from "../../lib/types";
import { useImeGuard } from "./useImeGuard";

const MAX_CHARS = 500;
const COUNTER_FROM = 420;
const SUCCESS_MS = 900;
/** Pause after the last key before asking the AI (design D4). */
const REFINE_DELAY_MS = 400;

/** The AI line under the bar: asked, answered, or failed (with the reason). */
type AiLine = { state: "pending" } | { state: "ready"; text: string } | { state: "error"; reason: string };

type Status = "idle" | "loading" | "success" | "error";

const DEFAULT_STATE: QuickInputState = {
  nativeLang: "vi",
  targetLang: "zh-CN",
  cycle: ["zh-CN", "zh-TW", "ko", "en"],
  uiLang: "vi",
  session: 0,
};

export function QuickInputApp() {
  const [info, setInfo] = useState<QuickInputState>(DEFAULT_STATE);
  const [value, setValue] = useState("");
  const [status, setStatus] = useState<Status>("idle");
  const [message, setMessage] = useState("");
  const [openKey, setOpenKey] = useState(0);
  /** Meaning of the last message pasted in (shown while the user types the reply). */
  const [reading, setReading] = useState<{ from: string; text: string } | null>(null);
  /** Instant offline translation of what is typed (fast tier), if available. */
  const [fast, setFast] = useState<FastView | null>(null);
  const fastReqRef = useRef(0);
  /** AI sentence for the current text, asked once the user pauses. */
  const [ai, setAi] = useState<AiLine | null>(null);
  const aiReqRef = useRef(0);
  /** The last send went out from the offline word list. */
  const [offline, setOffline] = useState(false);
  /** The current text came in by paste: it may be someone else's message to read. */
  const pastedRef = useRef(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const reqRef = useRef(0);
  const finishTimer = useRef<number | undefined>(undefined);
  const ime = useImeGuard();
  const t = useMemo(() => makeT(info.uiLang), [info.uiLang]);
  const valueRef = useRef(value);
  valueRef.current = value;
  const statusRef = useRef(status);
  statusRef.current = status;
  /** Session this webview belongs to; echoed on finish/cancel so late calls are ignored. */
  const sessionRef = useRef(info.session);
  sessionRef.current = info.session;

  const reset = () => {
    reqRef.current += 1; // invalidates any in-flight response
    window.clearTimeout(finishTimer.current);
    pastedRef.current = false;
    setValue("");
    setStatus("idle");
    setMessage("");
    setReading(null);
    setFast(null);
    aiReqRef.current += 1;
    setAi(null);
    setOffline(false);
  };

  useEffect(() => {
    void ipc.quickInputState().then(setInfo).catch(() => undefined);
    const win = getCurrentWebviewWindow();
    const offOpen = win.listen<QuickInputState>("quick-input:open", (ev) => {
      reset();
      setInfo(ev.payload);
      setOpenKey((k) => k + 1);
      requestAnimationFrame(() => inputRef.current?.focus());
    });
    const offClosed = win.listen("quick-input:closed", () => {
      // Closed by focus loss: keep the unsent draft in backend RAM (Up-arrow recall).
      if (valueRef.current.trim() && statusRef.current !== "success") {
        void ipc.quickInputCancel(sessionRef.current, valueRef.current).catch(() => undefined);
      }
      reset();
    });
    // "Clear RAM data": drop any text this (hidden) webview still holds.
    const offClear = win.listen("quick-input:clear", () => {
      valueRef.current = "";
      reset();
    });
    return () => {
      void offOpen.then((f) => f());
      void offClosed.then((f) => f());
      void offClear.then((f) => f());
    };
  }, []);

  // Fast tier: ask the backend (offline, < 1 ms) on every change. Pasted text
  // may be someone else's message to read, so it gets no preview.
  useEffect(() => {
    const id = ++fastReqRef.current;
    if (!value.trim() || pastedRef.current) {
      setFast(null);
      return;
    }
    void ipc
      .quickInputFast(value, info.targetLang)
      .then((v) => {
        if (id === fastReqRef.current) setFast(v);
      })
      .catch(() => undefined);
  }, [value, info.targetLang]);

  // AI tier: when the instant translation has unknown words, ask the AI once the
  // user pauses. Every key press cancels the wait and drops an older answer.
  useEffect(() => {
    const id = ++aiReqRef.current;
    setAi(null);
    const text = valueRef.current.trim();
    if (!fast || fast.complete || !text || pastedRef.current) return;
    const timer = window.setTimeout(() => {
      setAi({ state: "pending" });
      ipc
        .quickInputRefine(text, info.targetLang)
        .then((r) => {
          if (id === aiReqRef.current) setAi({ state: "ready", text: r });
        })
        .catch((e) => {
          if (id !== aiReqRef.current) return;
          const err = asCmdError(e);
          // Turned off in Settings: say nothing, the hint already says Enter uses AI.
          setAi(err.code === "refine_off" ? null : { state: "error", reason: errorMessage(t, err.code, err.detail) });
        });
    }, REFINE_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [fast, info.targetLang, t]);

  const cycleTarget = () => {
    const cycle = info.cycle.length > 0 ? info.cycle : DEFAULT_STATE.cycle;
    const i = cycle.indexOf(info.targetLang);
    const next: Lang = cycle[(i + 1) % cycle.length];
    setInfo({ ...info, targetLang: next });
    void ipc.quickInputSetTarget(next).catch(() => undefined);
    inputRef.current?.focus();
  };

  const submit = async (forceAi: boolean) => {
    const text = value.trim();
    if (!text || status === "success") return;
    const reqId = ++reqRef.current;
    setStatus("loading");
    setMessage("");
    try {
      const r = await ipc.quickInputSubmit(text, info.targetLang, pastedRef.current, forceAi);
      if (reqId !== reqRef.current) return;
      pastedRef.current = false;
      if (r.mode === "read") {
        // Someone else's message: show what it says, stay open for the reply,
        // which goes out in the sender's language.
        setInfo((i) => ({ ...i, targetLang: r.targetLang }));
        setReading({ from: r.sourceBadge, text: r.translated });
        setValue("");
        setStatus("idle");
        inputRef.current?.focus();
        return;
      }
      setStatus("success");
      setOffline(r.offline);
      setMessage(r.translated);
      finishTimer.current = window.setTimeout(() => {
        void ipc.quickInputFinish(sessionRef.current);
      }, SUCCESS_MS);
    } catch (e) {
      if (reqId !== reqRef.current) return;
      const err = asCmdError(e);
      if (err.code === "stale") return;
      setStatus("error");
      setMessage(errorMessage(t, err.code, err.detail));
    }
  };

  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    // Keys that confirm/cancel an IME composition belong to the IME.
    if (ime.isImeKey(e)) return;
    switch (e.key) {
      case "Enter":
        e.preventDefault();
        // Shift+Enter: always translate with AI, even when the word list knows every word.
        void submit(e.shiftKey);
        break;
      case "Tab":
        e.preventDefault();
        cycleTarget();
        break;
      case "Escape":
        e.preventDefault();
        void ipc.quickInputCancel(sessionRef.current, value);
        valueRef.current = "";
        reset();
        break;
      case "ArrowUp":
        if (value === "") {
          e.preventDefault();
          void ipc.quickInputRecall().then((s) => {
            if (s) setValue(s.slice(0, MAX_CHARS));
          });
        }
        break;
    }
  };

  const len = value.length;
  const pair = (
    <>
      <span>{LANG_BADGE[info.nativeLang]}</span>
      <ArrowRight size={10} strokeWidth={2} aria-hidden />
      {LANG_BADGE[info.targetLang]}
    </>
  );

  return (
    <div className="qi-root">
      <div className="qi-bar" key={openKey}>
        <button type="button" className="qi-pill" tabIndex={-1} onClick={cycleTarget}>
          {pair}
        </button>
        <input
          ref={inputRef}
          className="qi-input"
          value={value}
          maxLength={MAX_CHARS}
          placeholder={t(reading ? "quickInput.replyPlaceholder" : "quickInput.placeholder")}
          aria-label={t("quickInput.label")}
          spellCheck={false}
          autoComplete="off"
          onChange={(e) => {
            setValue(e.target.value);
            if (status === "error") setStatus("idle");
          }}
          onKeyDown={onKeyDown}
          onPaste={() => {
            pastedRef.current = true;
          }}
          onCompositionStart={ime.onCompositionStart}
          onCompositionEnd={ime.onCompositionEnd}
        />
        <div className="qi-status">
          {len >= COUNTER_FROM && status !== "success" && (
            <span className={`qi-counter${len >= MAX_CHARS ? " qi-counter--limit" : ""}`}>
              {len}/{MAX_CHARS}
            </span>
          )}
          {status === "loading" && <Spinner label={t("quickInput.translating")} />}
          {status === "success" && <Check className="qi-check" size={16} strokeWidth={2} aria-hidden />}
          {(status === "idle" || status === "error") && <Keycap>↵</Keycap>}
        </div>
      </div>
      {reading && status !== "success" && (
        <div className={`qi-footer qi-footer--read${fast ? " qi-footer--read-compact" : ""}`} role="status">
          <span className="qi-read-pair">
            {reading.from}
            <ArrowRight size={10} strokeWidth={2} aria-hidden />
            {LANG_BADGE[info.nativeLang]}
          </span>
          <span className="qi-read-text">{reading.text}</span>
        </div>
      )}
      {fast && (status === "idle" || status === "loading") && (
        <div className={`qi-footer qi-footer--fast${fast.complete || ai?.state === "ready" ? " qi-footer--fast-ready" : ""}`} role="status">
          <span className="qi-fast-text">{ai?.state === "ready" ? ai.text : fast.text || "…"}</span>
          <span className="qi-fast-hint">
            {fast.game ? `${fast.game} · ` : ""}
            {ai?.state === "ready"
              ? t("quickInput.aiReady")
              : ai?.state === "pending"
                ? t("quickInput.aiPending")
                : ai?.state === "error"
                  ? t("quickInput.aiFailed", { reason: ai.reason })
                  : fast.complete
                    ? t("quickInput.fastReady")
                    : t("quickInput.fastUnknown", { words: fast.unknown.join(", ") })}
          </span>
        </div>
      )}
      {status === "success" && (
        <div className="qi-footer qi-footer--success" role="status">
          <strong>{t(offline ? "quickInput.copiedOffline" : "quickInput.copied")}</strong>
          <span className="qi-preview">{message}</span>
        </div>
      )}
      {status === "error" && (
        <div className="qi-footer qi-footer--error" role="alert">
          <CircleExclamationPoint size={14} strokeWidth={1.5} aria-hidden />
          <span>{message}</span>
        </div>
      )}
    </div>
  );
}
