import { useState } from "react";
import { ExternalLink, Plus } from "lucide-react";
import { Button } from "../../../components/Button";
import { Banner, Card, Field } from "../../../components/Card";
import { Select } from "../../../components/Select";
import { Toggle } from "../../../components/Toggle";
import { errorMessage } from "../../../i18n";
import { ipc } from "../../../lib/ipc";
import { fromPreset, PRESETS } from "../../../lib/connections";
import type { PresetId } from "../../../lib/connections";
import { asCmdError, MAX_CONNECTIONS } from "../../../lib/types";
import type { Connection } from "../../../lib/types";
import { ConnectionCard } from "./ConnectionCard";
import type { PageProps } from "./types";

export function ProviderPage({ t, view, update, apply }: PageProps) {
  const s = view.settings;
  const conns = s.connections;
  const [preset, setPreset] = useState<PresetId>("gemini");
  const [guideError, setGuideError] = useState("");

  const save = (next: Connection[]) => void update({ connections: next });
  const replace = (i: number, c: Connection) => save(conns.map((x, j) => (j === i ? c : x)));
  const move = (i: number, delta: -1 | 1) => {
    const next = [...conns];
    const j = i + delta;
    if (j < 0 || j >= next.length) return;
    [next[i], next[j]] = [next[j], next[i]];
    save(next);
  };
  const remove = (i: number) => save(conns.filter((_, j) => j !== i));
  const add = () => conns.length < MAX_CONNECTIONS && save([...conns, fromPreset(preset, conns)]);

  // First run: one Gemini connection without a key gets the 3-step guide.
  const first = conns[0];
  const firstState = first ? view.connections[first.id] : undefined;
  const usable = conns.some((c) => c.enabled && (c.kind === "mock" || view.connections[c.id]?.hasKey
    || view.connections[c.id]?.keyOptional));
  const showGuide = !usable && first?.kind === "gemini" && !firstState?.hasKey;

  const openGeminiKeyPage = async () => {
    try {
      await ipc.openKeyPage("gemini");
    } catch (e) {
      const err = asCmdError(e);
      setGuideError(errorMessage(t, err.code, err.detail));
    }
  };

  const presetOpts = PRESETS.map((id) => ({ value: id, label: t(`settings.provider.presets.${id}`) }));

  return (
    <>
      {!usable && <Banner>{t("settings.provider.emptyBanner")}</Banner>}

      {showGuide && (
        <Card title={t("settings.provider.guideTitle")}>
          <ol className="guide-list">
            <li>{t("settings.provider.guide1")}</li>
            <li>{t("settings.provider.guide2")}</li>
            <li>{t("settings.provider.guide3")}</li>
          </ol>
          <div className="key-row">
            <Button variant="primary" icon={<ExternalLink size={16} strokeWidth={1.5} />}
              onClick={() => void openGeminiKeyPage()}>
              {t("settings.provider.getKey")}
            </Button>
          </div>
          {guideError && <div className="status-line status-line--error">{guideError}</div>}
        </Card>
      )}

      <Card title={t("settings.provider.sectionConnections")} desc={t("settings.provider.connectionsDesc")}>
        <div className="conn-list">
          {conns.map((c, i) => (
            <ConnectionCard key={c.id} t={t} ui={s.ui_lang} conn={c} index={i} total={conns.length}
              st={view.connections[c.id]}
              onChange={(next) => replace(i, next)} onMove={(d) => move(i, d)} onRemove={() => remove(i)}
              onView={apply} />
          ))}
        </div>
        {conns.length < MAX_CONNECTIONS ? (
          <div className="key-row">
            <div className="conn-add__select">
              <Select<PresetId> label={t("settings.provider.preset")} value={preset} options={presetOpts}
                onChange={setPreset} />
            </div>
            <Button variant="outline" icon={<Plus size={16} strokeWidth={1.5} />} onClick={add}>
              {t("settings.provider.addConnection")}
            </Button>
          </div>
        ) : (
          <p className="muted-text">{t("settings.provider.maxReached", { n: MAX_CONNECTIONS })}</p>
        )}
        <p className="muted-text conn-note">{t("settings.provider.keyHint")}</p>
      </Card>

      <Card title={t("settings.provider.sectionOutbound")}>
        <Field label={t("settings.provider.autoPaste")}>
          <Toggle label={t("settings.provider.autoPaste")} checked={s.auto_paste_enabled}
            onChange={(v) => void update({ auto_paste_enabled: v })} />
        </Field>
        <Banner>{t("settings.provider.autoPasteWarn")}</Banner>
      </Card>
    </>
  );
}
