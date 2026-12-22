import { useState } from "react";
import { Banner, Card, Field } from "../../../components/Card";
import { Button } from "../../../components/Button";
import { Segmented } from "../../../components/Segmented";
import { Toggle } from "../../../components/Toggle";
import { errorMessage } from "../../../i18n";
import type { TypingMethod } from "../../../lib/types";
import type { PageProps } from "./types";

/** Direct typing (opt-in): turning it on needs a second, explicit click after the warning. */
export function DirectTypingCard({ t, view, update }: Pick<PageProps, "t" | "view" | "update">) {
  const on = view.settings.direct_typing;
  const status = view.directTyping;
  const [confirming, setConfirming] = useState(false);
  const hasMachine = view.settings.connections.some((c) => c.enabled && (c.kind === "deepl" || c.kind === "google_cloud"));

  return (
    <Card title={t("settings.lang.sectionDirect")} desc={t("settings.lang.directDesc")}>
      <Field label={t("settings.lang.direct")} hint={t("settings.lang.directHint")}>
        <Toggle label={t("settings.lang.direct")} checked={on || confirming}
          onChange={(v) => {
            if (v) setConfirming(true);
            else {
              setConfirming(false);
              void update({ direct_typing: false });
            }
          }} />
      </Field>
      {confirming && !on && (
        <Banner tone="warning" action={
          <div className="banner__actions">
            <Button variant="outline" onClick={() => setConfirming(false)}>{t("settings.lang.directCancel")}</Button>
            <Button variant="primary" onClick={() => {
              setConfirming(false);
              void update({ direct_typing: true });
            }}>{t("settings.lang.directConfirm")}</Button>
          </div>
        }>
          {t("settings.lang.directWarn")}
        </Banner>
      )}
      <Field label={t("settings.lang.typingMethod")} hint={t("settings.lang.typingMethodHint")}>
        <Segmented<TypingMethod> label={t("settings.lang.typingMethod")} value={view.settings.typing_method}
          options={[
            { value: "telex", label: "Telex" },
            { value: "vni", label: "VNI" },
          ]}
          onChange={(v) => void update({ typing_method: v })} />
      </Field>
      <Field label={t("settings.lang.liveAi")} hint={t("settings.lang.liveAiHint")}>
        <Toggle label={t("settings.lang.liveAi")} checked={view.settings.live_ai}
          onChange={(v) => void update({ live_ai: v })} />
      </Field>
      {/* The live ◆ line needs a machine-translation connection (DeepL / Google Cloud). */}
      <p className="field__hint">{t(hasMachine ? "settings.lang.machineOn" : "settings.lang.machineOff")}</p>
      {on && status.running && <Banner tone="info">{t("settings.lang.directRunning")}</Banner>}
      {on && !status.running && status.error && <Banner tone="danger">{errorMessage(t, status.error)}</Banner>}
    </Card>
  );
}