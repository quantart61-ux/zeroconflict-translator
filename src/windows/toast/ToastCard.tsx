import type { CSSProperties } from "react";
import { ArrowRight, Check, CircleExclamationPoint, Pin, Undo2 } from "lucide-react";
import { Pill } from "../../components/Pill";
import { errorMessage, makeT } from "../../i18n";
import type { Item } from "./ToastApp";

const PROVIDER_TAG: Record<string, string> = {
  gemini: "gemini",
  openai_compatible: "openai",
  google_cloud: "google",
  deepl: "deepl",
  mock: "mock",
  preview: "",
};

interface Props {
  item: Item;
  /** Cursor over the popup, or pinned: whole text, scrollable, timer stopped. */
  open: boolean;
}

/** One toast card. All dynamic text is rendered as React text nodes (plain text). */
export function ToastCard({ item, open }: Props) {
  const { toast, leaving, pinned } = item;
  const t = makeT(toast.uiLang);
  const isError = toast.kind === "error";
  const isPending = toast.kind === "pending";
  const text = isError
    ? errorMessage(t, toast.errorCode, toast.errorDetail)
    : isPending
      ? t("toast.translating")
      : toast.text;
  const from = toast.durationMs > 0 ? Math.min(1, item.remaining / toast.durationMs) : 1;
  const style = {
    "--toast-alpha": String(toast.opacity),
    fontSize: `${toast.fontSize}px`,
  } as CSSProperties;

  return (
    <div
      className={`toast${isError ? " toast--error" : ""}${isPending ? " toast--pending" : ""}${open ? " toast--open" : ""}${pinned ? " toast--pinned" : ""}${leaving ? " toast--leaving" : ""}`}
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
          <span className="toast__tag">
            {toast.busy && <span className="toast__busy" title={t("toast.translating")} aria-label={t("toast.translating")} />}
            {pinned && <Pin size={12} strokeWidth={2} aria-label={t("toast.pinned")} />}
            {PROVIDER_TAG[toast.provider] ?? ""}
          </span>
        )}
      </div>
      <p className={`toast__text${isPending ? " toast__text--pending" : ""}`}>{text}</p>
      {toast.kind === "sent" && toast.subtext && (
        <p className="toast__back" title={t("toast.backTitle")}>
          <Undo2 size={12} strokeWidth={1.5} aria-hidden />
          <span>{toast.subtext}</span>
        </p>
      )}
      {!pinned && !isPending && (
        <div
          key={item.run}
          className="toast__progress"
          style={{ animationDuration: `${item.remaining}ms`, "--from": String(from) } as CSSProperties}
        />
      )}
    </div>
  );
}
