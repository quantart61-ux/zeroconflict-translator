import { ArrowRight, ExternalLink, KeyRound, Lightbulb, MessageCircleReply, MessageSquareText, Repeat, Keyboard } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "../../../components/Button";
import { Banner, Card } from "../../../components/Card";
import { ipc } from "../../../lib/ipc";
import type { PageId } from "../Sidebar";
import type { PageProps } from "./types";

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
export function GuidePage({ t, view, onGo }: PageProps & { onGo: (p: PageId) => void }) {
  const s = view.settings;
  const vars = { hotkey: s.hotkey_quick_input, pause: s.hotkey_toggle_pause || "—" };
  const g = (k: string) => t(`settings.guide.${k}`, vars);
  const range = (prefix: string, n: number) => Array.from({ length: n }, (_, i) => g(`${prefix}${i + 1}`));
  const usable = s.connections.some((c) => c.enabled
    && (c.kind === "mock" || view.connections[c.id]?.hasKey || view.connections[c.id]?.keyOptional));

  return (
    <>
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
        <p className="guide-note">{g("readNote")}</p>
      </Section>

      <Section icon={<MessageCircleReply size={18} strokeWidth={1.5} aria-hidden />} title={g("sendTitle")}>
        <Steps items={range("send", 4)} />
        <p className="guide-note">{g("sendNote")}</p>
        <p className="guide-note">{g("sendFast")}</p>
      </Section>

      <Section icon={<Keyboard size={18} strokeWidth={1.5} aria-hidden />} title={g("directTitle")}>
        <Steps items={range("direct", 3)} />
        <p className="guide-note">{g("directNote")}</p>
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
