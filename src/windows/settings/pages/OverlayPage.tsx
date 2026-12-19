import { useState } from "react";
import { Play } from "lucide-react";
import { Button } from "../../../components/Button";
import { Banner, Card, Field } from "../../../components/Card";
import { Segmented } from "../../../components/Segmented";
import { Slider } from "../../../components/Slider";
import { ipc } from "../../../lib/ipc";
import type { ToastCorner } from "../../../lib/types";
import type { PageProps } from "./types";

const CORNERS: ToastCorner[] = ["top-left", "top-right", "bottom-left", "bottom-right"];

export function OverlayPage({ t, view, update }: PageProps) {
  const s = view.settings;
  const [busy, setBusy] = useState(false);

  const preview = async () => {
    setBusy(true);
    try {
      await ipc.previewToast();
    } finally {
      window.setTimeout(() => setBusy(false), 400);
    }
  };

  return (
    <>
      <Card title={t("settings.overlay.sectionToast")}>
        <Field label={t("settings.overlay.corner")}>
          <Segmented<ToastCorner> label={t("settings.overlay.corner")} value={s.toast_corner}
            options={CORNERS.map((c) => ({ value: c, label: t(`settings.overlay.corners.${c}`) }))}
            onChange={(v) => void update({ toast_corner: v })} />
        </Field>
        <Field label={t("settings.overlay.opacity")}>
          <Slider label={t("settings.overlay.opacity")} value={s.toast_opacity} min={0.5} max={1} step={0.02}
            format={(v) => `${Math.round(v * 100)}%`} onCommit={(v) => void update({ toast_opacity: v })} />
        </Field>
        <Field label={t("settings.overlay.fontSize")}>
          <Segmented<string> label={t("settings.overlay.fontSize")} value={String(s.toast_font_size)}
            options={["14", "15", "16"].map((v) => ({ value: v, label: `${v}px` }))}
            onChange={(v) => void update({ toast_font_size: Number(v) })} />
        </Field>
        <Field label={t("settings.overlay.margin")}>
          <Slider label={t("settings.overlay.margin")} value={s.toast_margin_pct} min={0} max={10} step={0.5}
            format={(v) => `${v}%`} onCommit={(v) => void update({ toast_margin_pct: v })} />
        </Field>
        <Field label={t("settings.overlay.maxChars")}>
          <Slider label={t("settings.overlay.maxChars")} value={s.toast_max_chars} min={50} max={500} step={10}
            onCommit={(v) => void update({ toast_max_chars: v })} />
        </Field>
        <Field label={t("settings.overlay.preview")} hint={t("settings.overlay.previewHint")}>
          <Button variant="outline" icon={<Play size={16} strokeWidth={1.5} />} onClick={() => void preview()}
            disabled={busy}>
            {t("settings.overlay.preview")}
          </Button>
        </Field>
      </Card>
      <Banner tone="info">{t("settings.overlay.fullscreenNote")}</Banner>
    </>
  );
}
