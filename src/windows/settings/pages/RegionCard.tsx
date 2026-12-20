import { useEffect, useState } from "react";
import { ScanText } from "lucide-react";
import { Button } from "../../../components/Button";
import { Card, Field } from "../../../components/Card";
import { Pill } from "../../../components/Pill";
import { ipc } from "../../../lib/ipc";
import type { Lang } from "../../../lib/types";
import { HotkeyField } from "../HotkeyField";
import type { PageProps } from "./types";

const LANG_NAMES: Record<Lang, string> = {
  vi: "Tiếng Việt",
  en: "English",
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  ko: "한국어",
};

/** Translate a screen region: for games whose chat cannot be copied. */
export function RegionCard({ t, view, update }: Pick<PageProps, "t" | "view" | "update">) {
  const s = view.settings;
  const [ocr, setOcr] = useState<Lang[] | null>(null);

  useEffect(() => {
    void ipc.ocrLanguages().then(setOcr, () => setOcr([]));
  }, []);

  // Languages the user reads (every enabled one except their own) with no OCR pack.
  const missing = ocr ? s.enabled_target_langs.filter((l) => l !== s.native_lang && !ocr.includes(l)) : [];

  return (
    <Card title={t("settings.region.section")} desc={t("settings.region.desc")}>
      <Field label={t("settings.region.area")} hint={t(s.region ? "settings.region.areaSet" : "settings.region.areaNone")}>
        <Button variant="outline" icon={<ScanText size={16} strokeWidth={1.5} />} onClick={() => void ipc.openRegionPicker()}>
          {t(s.region ? "settings.region.repick" : "settings.region.pick")}
        </Button>
      </Field>
      <Field label={t("settings.region.hotkey")} hint={t("settings.region.hotkeyHint")} stack>
        <HotkeyField t={t} label={t("settings.region.hotkey")} value={s.hotkey_region} allowUnset
          backendError={view.hotkeys.region} onChange={(v) => void update({ hotkey_region: v })} />
      </Field>
      <Field label={t("settings.region.hotkeyPick")} stack>
        <HotkeyField t={t} label={t("settings.region.hotkeyPick")} value={s.hotkey_region_pick} allowUnset
          backendError={view.hotkeys.regionPick} onChange={(v) => void update({ hotkey_region_pick: v })} />
      </Field>
      <Field label={t("settings.region.ocr")} hint={missing.length > 0 ? t("settings.region.ocrMissing", {
        langs: missing.map((l) => LANG_NAMES[l]).join(", "),
      }) : t("settings.region.ocrHint")} stack>
        <div className="pill-row">
          {ocr === null ? null : ocr.length === 0 ? (
            <Pill tone="muted">{t("settings.region.ocrNone")}</Pill>
          ) : (
            ocr.map((l) => (
              <Pill key={l} tone="accent">{LANG_NAMES[l]}</Pill>
            ))
          )}
        </div>
      </Field>
    </Card>
  );
}
