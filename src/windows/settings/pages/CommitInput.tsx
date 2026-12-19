import { useEffect, useRef, useState } from "react";

/**
 * Text field that saves on blur / Enter (not on every keystroke). With
 * `autoCommitMs` it also saves once typing pauses, so closing the window right
 * after typing does not lose the text. Not for fields that are validated as a
 * whole (endpoints): a half-typed value would show an error.
 */
export function CommitInput({ value, label, placeholder, type, maxLength, autoCommitMs, onCommit }: {
  value: string; label: string; placeholder?: string; type?: "text" | "number"; maxLength?: number;
  autoCommitMs?: number; onCommit: (v: string) => void;
}) {
  const [local, setLocal] = useState(value);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => setLocal(value), [value]);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const commit = (v: string) => {
    window.clearTimeout(timer.current);
    if (v !== value) onCommit(v);
  };

  return (
    <input className="input input--wide" value={local} aria-label={label} placeholder={placeholder}
      type={type ?? "text"} min={type === "number" ? 0 : undefined} maxLength={maxLength}
      spellCheck={false} autoComplete="off"
      onChange={(e) => {
        const v = e.target.value;
        setLocal(v);
        if (autoCommitMs) {
          window.clearTimeout(timer.current);
          timer.current = window.setTimeout(() => commit(v), autoCommitMs);
        }
      }}
      onBlur={() => commit(local)}
      onKeyDown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()} />
  );
}
