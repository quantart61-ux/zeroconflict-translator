import { useState } from "react";
import { Ban, Check, ClipboardCopy, EyeOff, Gamepad2, MemoryStick, RotateCcw } from "lucide-react";
import { Button } from "../../../components/Button";
import { Card } from "../../../components/Card";
import { errorMessage } from "../../../i18n";
import { ipc } from "../../../lib/ipc";
import { asCmdError } from "../../../lib/types";
import type { PageProps } from "./types";

const POINTS = [
  { key: "p1", icon: MemoryStick },
  { key: "p2", icon: EyeOff },
  { key: "p3", icon: Ban },
  { key: "p4", icon: Gamepad2 },
] as const;

export function SecurityPage({ t, view, onShowDisclaimer }: PageProps & { onShowDisclaimer: () => void }) {
  const [cleared, setCleared] = useState(false);
  const [diag, setDiag] = useState<{ text: string; error: string }>({ text: "", error: "" });

  const copyDiag = async () => {
    try {
      setDiag({ text: await ipc.copyDiagnostics(), error: "" });
    } catch (e) {
      const err = asCmdError(e);
      setDiag({ text: "", error: errorMessage(t, err.code, err.detail) });
    }
  };

  const clear = async () => {
    await ipc.clearRamData();
    setCleared(true);
    window.setTimeout(() => setCleared(false), 2000);
  };

  return (
    <>
      <Card title={t("settings.security.sectionPrivacy")}>
        <ul className="point-list">
          {POINTS.map(({ key, icon: Icon }) => (
            <li key={key}>
              <Icon size={16} strokeWidth={1.5} aria-hidden />
              <span>{t(`settings.security.${key}`)}</span>
            </li>
          ))}
        </ul>
        <div className="key-row">
          <Button variant="danger" onClick={() => void clear()}>{t("settings.security.clearRam")}</Button>
          {cleared && (
            <span className="status-line status-line--success">
              <Check size={14} strokeWidth={2} aria-hidden />
              {t("settings.security.cleared")}
            </span>
          )}
        </div>
      </Card>
      <Card title={t("settings.security.sectionDiag")} desc={t("settings.security.diagDesc")}>
        <div className="key-row">
          <Button variant="outline" icon={<ClipboardCopy size={16} strokeWidth={1.5} />} onClick={() => void copyDiag()}>
            {t("settings.security.copyDiag")}
          </Button>
          {diag.text && (
            <span className="status-line status-line--success">
              <Check size={14} strokeWidth={2} aria-hidden />
              {t("settings.security.diagCopied")}
            </span>
          )}
          {diag.error && <span className="status-line status-line--error">{diag.error}</span>}
        </div>
        {diag.text && <pre className="diag-text">{diag.text}</pre>}
      </Card>
      <Card title={t("settings.security.sectionAbout")}>
        <p className="muted-text">{t("settings.security.about")}</p>
        <p className="muted-text">
          {t("app.name")} · {t("common.version")} {view.version}
        </p>
        <Button variant="ghost" icon={<RotateCcw size={16} strokeWidth={1.5} />} onClick={onShowDisclaimer}>
          {t("settings.security.showDisclaimer")}
        </Button>
      </Card>
    </>
  );
}
