import { useEffect, useState } from "react";

/** Text field that saves on blur / Enter (not on every keystroke). */
export function CommitInput({ value, label, placeholder, type, onCommit }: {
  value: string; label: string; placeholder?: string; type?: "text" | "number";
  onCommit: (v: string) => void;
}) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input className="input input--wide" value={local} aria-label={label} placeholder={placeholder}
      type={type ?? "text"} min={type === "number" ? 0 : undefined}
      spellCheck={false} autoComplete="off"
      onChange={(e) => setLocal(e.target.value)}
      onBlur={() => local !== value && onCommit(local)}
      onKeyDown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()} />
  );
}
