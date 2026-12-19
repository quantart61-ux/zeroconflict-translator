import type { ReactNode } from "react";

interface Props {
  tone?: "default" | "accent" | "success" | "muted";
  children: ReactNode;
  className?: string;
}

export function Pill({ tone = "default", children, className }: Props) {
  const cls = ["pill", tone !== "default" ? `pill--${tone}` : "", className ?? ""].join(" ").trim();
  return <span className={cls}>{children}</span>;
}

export function Keycap({ children }: { children: ReactNode }) {
  return <kbd className="keycap">{children}</kbd>;
}

/** 14px circular spinner, 1.5px stroke, accent color. */
export function Spinner({ label }: { label?: string }) {
  return (
    <svg className="spinner" viewBox="0 0 14 14" fill="none" role="status" aria-label={label}>
      <circle cx="7" cy="7" r="6" stroke="currentColor" strokeOpacity="0.2" strokeWidth="1.5" />
      <path d="M13 7a6 6 0 0 0-6-6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}
