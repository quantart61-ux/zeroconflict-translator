import { useEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { Button } from "../../components/Button";
import { Keycap } from "../../components/Pill";
import type { TFunction } from "../../i18n";
import { ipc } from "../../lib/ipc";

interface Props {
  t: TFunction;
  value: string;
  /** Backend registration error code (`invalid` | `in_use`) or null. */
  backendError: string | null;
  allowUnset?: boolean;
  label: string;
  onChange: (combo: string) => void;
}

const MODIFIER_CODES = new Set([
  "ControlLeft", "ControlRight", "AltLeft", "AltRight", "ShiftLeft", "ShiftRight", "MetaLeft", "MetaRight",
]);

function keyName(code: string): string {
  if (code.startsWith("Key")) return code.slice(3);
  if (code.startsWith("Digit")) return code.slice(5);
  if (code.startsWith("Arrow")) return code.slice(5);
  return code;
}

/** Records a key combination by pressing it (no free text entry). */
export function HotkeyField({ t, value, backendError, allowUnset, label, onChange }: Props) {
  const [recording, setRecording] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const captureRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (recording) captureRef.current?.focus();
  }, [recording]);

  const onKeyDown = async (e: KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape" && !e.ctrlKey && !e.altKey && !e.metaKey) {
      setRecording(false);
      return;
    }
    if (MODIFIER_CODES.has(e.code)) return;
    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");
    if (e.metaKey) parts.push("Win");
    parts.push(keyName(e.code));
    try {
      const check = await ipc.checkHotkey(parts.join("+"));
      if (check.error || !check.normalized) {
        setError(t("settings.lang.hotkeyInvalid"));
        return;
      }
      setError(null);
      setWarning(
        check.warning === "system_reserved"
          ? t("settings.lang.hotkeyWarnSystem")
          : check.warning === "editing_shortcut"
            ? t("settings.lang.hotkeyWarnEditing")
            : null,
      );
      setRecording(false);
      onChange(check.normalized);
    } catch {
      setError(t("settings.lang.hotkeyInvalid"));
    }
  };

  const shown = backendError === "in_use"
    ? t("settings.lang.hotkeyInUse")
    : backendError === "invalid"
      ? t("settings.lang.hotkeyInvalid")
      : error;

  return (
    <div className="hotkey">
      <div className="hotkey__row">
        {recording ? (
          <button
            ref={captureRef}
            type="button"
            className="hotkey__capture"
            aria-label={label}
            onKeyDown={onKeyDown}
            onBlur={() => setRecording(false)}
          >
            {t("settings.lang.hotkeyRecord")}
          </button>
        ) : (
          <span className="hotkey__keys" aria-label={label}>
            {value ? value.split("+").map((k) => <Keycap key={k}>{k}</Keycap>) : (
              <span className="hotkey__none">{t("settings.lang.hotkeyNone")}</span>
            )}
          </span>
        )}
        <Button variant="ghost" onClick={() => setRecording((r) => !r)}>
          {t("settings.lang.hotkeyChange")}
        </Button>
        {allowUnset && value && !recording && (
          <Button variant="ghost" onClick={() => onChange("")}>
            {t("settings.lang.hotkeyUnset")}
          </Button>
        )}
      </div>
      {shown && <div className="status-line status-line--error">{shown}</div>}
      {!shown && warning && <div className="status-line hotkey__warn">{warning}</div>}
    </div>
  );
}
