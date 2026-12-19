import type { ReactNode } from "react";
import { CircleX, Info, TriangleExclamationPoint } from "lucide-react";

export function Card({ title, desc, children }: { title?: ReactNode; desc?: string; children: ReactNode }) {
  return (
    <section className="card">
      {title && <h2 className="card__title">{title}</h2>}
      {desc && <p className="card__desc">{desc}</p>}
      {children}
    </section>
  );
}

interface FieldProps {
  label: string;
  hint?: string;
  stack?: boolean;
  children: ReactNode;
}

export function Field({ label, hint, stack, children }: FieldProps) {
  return (
    <div className={stack ? "field field--stack" : "field"}>
      <div>
        <div className="field__label">{label}</div>
        {hint && <div className="field__hint">{hint}</div>}
      </div>
      <div className="field__control">{children}</div>
    </div>
  );
}

interface BannerProps {
  tone?: "warning" | "info" | "danger";
  children: ReactNode;
  action?: ReactNode;
}

export function Banner({ tone = "warning", children, action }: BannerProps) {
  const Icon = tone === "info" ? Info : tone === "danger" ? CircleX : TriangleExclamationPoint;
  return (
    <div className={`banner${tone !== "warning" ? ` banner--${tone}` : ""}`} role={tone === "danger" ? "alert" : "note"}>
      <Icon size={16} strokeWidth={1.5} />
      <div className="banner__text">{children}</div>
      {action}
    </div>
  );
}
