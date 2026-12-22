import { ArrowRight, ExternalLink, Globe, KeyRound, Lightbulb, MessageCircleReply, MessageSquareText, Repeat, Keyboard, ScanText } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "../../../components/Button";
import { Banner, Card, Field } from "../../../components/Card";
import { Select } from "../../../components/Select";
import { ipc } from "../../../lib/ipc";
import { ALL_LANGS, LANG_BADGE, directTypingSupported, inputHintKey } from "../../../lib/types";
import type { PageId } from "../Sidebar";
import type { PageProps } from "./types";
import { UiLangSelect } from "./UiLangSelect";

/** Numbered steps; each step is a plain-text i18n string. */
function Steps({ items }: { items: string[] }) {
  return (
    <ol className="guide-steps">
      {items.map((s, i) => (
        <li key={i}>
          <span className="guide-steps__n" aria-hidden>{i + 1}</span>
          <span>{s}</span>
        </li>
      ))}
    </ol>
  );
}

function Section({ icon, title, children }: { icon: ReactNode; title: string; children: ReactNode }) {
  return (
    <Card title={<span className="guide-title">{icon}{title}</span>}>
      <div className="guide-body">{children}</div>
    </Card>
  );
}

/** How to use the app, in plain words. All text is plain i18n text. */
export function GuidePage({ t, view, update, onGo }: PageProps & { onGo: (p: PageId) => void }) {
  const s = view.settings;
  const vars = {
    hotkey: s.hotkey_quick_input,
    pause: s.hotkey_toggle_pause || "—",
    active: t("common.active"),
    paused: t("common.paused"),
    trayPause: t("tray.pause"),
    trayQuit: t("tray.quit"),
    pin: s.hotkey_pin_toast || "—",
    region: s.hotkey_region || "—",
    regionPick: s.hotkey_region_pick || "—",
    overlay: t("settings.nav.overlay"),
    regionSection: t("settings.region.section"),
  };
  const vietnamese = directTypingSupported(s.native_lang);
  const langOpts = ALL_LANGS.map((l) => ({ value: l, label: `${t(`langs.${l}`)} · ${LANG_BADGE[l]}` }));
  const g = (k: string) => t(`settings.guide.${k}`, vars);
  const range = (prefix: string, n: number) => Array.from({ length: n }, (_, i) => g(`${prefix}${i + 1}`));
  const usable = s.connections.some((c) => c.enabled
    && (c.kind === "mock" || view.connections[c.id]?.hasKey || view.connections[c.id]?.keyOptional));

  return (
    <>
      {/* First, so someone who cannot read this language can switch it. */}
      <Section icon={<Globe size={18} strokeWidth={1.5} aria-hidden />} title={g("startTitle")}>
        <p>{g("langPickHint")}</p>
        <Field label={t("settings.lang.uiLang")}>
          <UiLangSelect t={t} view={view} update={update} />
        </Field>
        <Field label={t("settings.lang.native")} hint={t(inputHintKey(s.native_lang))}>
          <Select label={t("settings.lang.native")} value={s.native_lang} options={langOpts}
            onChange={(v) => void update({ native_lang: v })} />
        </Field>
        <Steps items={range("run", 3)} />
      </Section>

      <p className="guide-lead">{g("lead")}</p>
      {!usable && (
        <Banner tone="danger" action={<Button onClick={() => onGo("provider")}>{g("setupAction")}</Button>}>
          {g("setupFirst")}
        </Banner>
      )}

      <Section icon={<MessageSquareText size={18} strokeWidth={1.5} aria-hidden />} title={g("readTitle")}>
        <p className="guide-sub">{g("readWay1")}</p>
        <Steps items={range("readA", 2)} />
        <p className="guide-sub">{g("readWay2")}</p>
        <Steps items={range("readB", 3)} />
        <p className="guide-sub">{g("popupTitle")}</p>
        <p>{g("popup1")}</p>
        <p className="guide-note">{g("readNote")}</p>
      </Section>

      <Section icon={<ScanText size={18} strokeWidth={1.5} aria-hidden />} title={g("regionTitle")}>
        <Steps items={range("region", 3)} />
        <p className="guide-note">{g("regionNote")}</p>
      </Section>

      <Section icon={<MessageCircleReply size={18} strokeWidth={1.5} aria-hidden />} title={g("sendTitle")}>
        <Steps items={range("send", 4)} />
        <p className="guide-note">{g("sendNote")}</p>
        {vietnamese && <p className="guide-note">{g("sendFast")}</p>}
      </Section>

      {/* Direct typing reads raw keys (Telex/VNI), below any Windows input
          method: shown only to people whose language it can read. */}
      <Section icon={<Keyboard size={18} strokeWidth={1.5} aria-hidden />} title={g("directTitle")}>
        {vietnamese
          ? <>
              <Steps items={range("direct", 3)} />
              {/* Each line starts with its own mark (✦ ● ○), so no list bullets. */}
              {["markAi", "markReady", "markMachine", "markWait"].map((k) => <p key={k}>{g(k)}</p>)}
              <p className="guide-note">{g("directNote")}</p>
            </>
          : <p>{t("settings.lang.directOnlyVi", { hotkey: s.hotkey_quick_input })}</p>}
      </Section>

      <Section icon={<Repeat size={18} strokeWidth={1.5} aria-hidden />} title={g("langTitle")}>
        <p>{g("lang1")}</p>
        <p>{g("lang2")}</p>
      </Section>

      <Section icon={<KeyRound size={18} strokeWidth={1.5} aria-hidden />} title={g("keyTitle")}>
        <p>{g("keyWhat")}</p>
        <Steps items={range("key", 4)} />
        <div className="key-row">
          <Button variant="outline" icon={<ExternalLink size={16} strokeWidth={1.5} />}
            onClick={() => void ipc.openKeyPage("gemini")}>
            {g("keyOpen")}
          </Button>
          <Button variant="ghost" icon={<ArrowRight size={16} strokeWidth={1.5} />} onClick={() => onGo("provider")}>
            {g("keyGoSettings")}
          </Button>
        </div>
        <p className="guide-sub">{g("quotaTitle")}</p>
        <p>{g("quota1")}</p>
        <p>{g("quota2")}</p>
        <p className="guide-sub">{g("gatewayTitle")}</p>
        <p>{g("gateway1")}</p>
        <p className="guide-sub">{g("speedTitle")}</p>
        <p>{g("speed1")}</p>
        <p>{g("speed2")}</p>
        <p className="guide-note">{g("keySafe")}</p>
      </Section>

      <Section icon={<Lightbulb size={18} strokeWidth={1.5} aria-hidden />} title={g("tipsTitle")}>
        <ul className="guide-tips">
          {range("tip", 5).map((tip, i) => <li key={i}>{tip}</li>)}
        </ul>
      </Section>
    </>
  );
}
