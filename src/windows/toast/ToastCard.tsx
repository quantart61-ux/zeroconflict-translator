import type { CSSProperties } from "react";
import { ArrowRight, Check, CircleExclamationPoint, Undo2 } from "lucide-react";
import { Pill } from "../../components/Pill";
import { errorMessage, makeT } from "../../i18n";
import type { ToastPayload } from "../../lib/types";

const PROVIDER_TAG: Record<string, string> = {
  gemini: "gemini",
  openai_compatible: "openai",
  google_cloud: "google",
  deepl: "deepl",
  mock: "mock",
  preview: "",
};

interface Props {
  toast: ToastPayload;
  leaving: boolean;
}

/** One toast card. All dynamic text is rendered as React text nodes (plain text). */
export function ToastCard({ toast, leaving }: Props) {
  const t = makeT(toast.uiLang);
  const isError = toast.kind === "error";
  const text = isError ? errorMessage(t, toast.errorCode, toast.errorDetail) : toast.text;
  const style = {
    "--toast-alpha": String(toast.opacity),
    fontSize: `${toast.fontSize}px`,
  } as CSSProperties;

  return (
    <div
      className={`toast${isError ? " toast--error" : ""}${leaving ? " toast--leaving" : ""}`}
      style={style}
      role="status"
      aria-live="polite"
    >
      <div className="toast__top">
        {toast.kind === "preview" ? (
          <Pill tone="accent">{t("toast.previewBadge")}</Pill>
        ) : (
          <Pill tone={isError ? "default" : "accent"}>
            {toast.sourceBadge}
            <ArrowRight size={10} strokeWidth={2} aria-hidden />
            {toast.targetBadge}
          </Pill>
        )}
        {isError ? (
          <span className="toast__tag toast__tag--error">
            <CircleExclamationPoint size={14} strokeWidth={1.5} aria-hidden />
            {t("toast.error")}
          </span>
        ) : toast.kind === "sent" ? (
          <span className="toast__tag toast__tag--sent">
            <Check size={12} strokeWidth={2} aria-hidden />
            {t("toast.copied")}
          </span>
        ) : (
          <span className="toast__tag">{PROVIDER_TAG[toast.provider] ?? ""}</span>
        )}
      </div>
      <p className="toast__text">{text}</p>
      {toast.kind === "sent" && toast.subtext && (
        <p className="toast__back" title={t("toast.backTitle")}>
          <Undo2 size={12} strokeWidth={1.5} aria-hidden />
          <span>{toast.subtext}</span>
        </p>
      )}
      <div className="toast__progress" style={{ animationDuration: `${toast.durationMs}ms` }} />
    </div>
  );
}
