import { BookOpen, KeyRound, Languages, Layers, MessagesSquare, Pause, Play, ShieldCheck } from "lucide-react";
import type { TFunction } from "../../i18n";

export type PageId = "guide" | "langHotkeys" | "overlay" | "provider" | "security";

const NAV: { id: PageId; icon: typeof Languages }[] = [
  { id: "guide", icon: BookOpen },
  { id: "langHotkeys", icon: Languages },
  { id: "overlay", icon: Layers },
  { id: "provider", icon: KeyRound },
  { id: "security", icon: ShieldCheck },
];

interface Props {
  t: TFunction;
  page: PageId;
  onPage: (p: PageId) => void;
  paused: boolean;
  onTogglePause: () => void;
  version: string;
}

export function Sidebar({ t, page, onPage, paused, onTogglePause, version }: Props) {
  return (
    <nav className="sidebar" aria-label={t("settings.title")}>
      <div className="sidebar__brand">
        <span className="sidebar__logo" aria-hidden>
          <MessagesSquare size={18} strokeWidth={1.5} />
        </span>
        <span className="sidebar__name">{t("app.name")}</span>
      </div>
      <button
        type="button"
        className={`status-pill${paused ? "" : " status-pill--on"}`}
        onClick={onTogglePause}
        aria-pressed={!paused}
        title={t(paused ? "common.resumeHint" : "common.pauseHint")}
      >
        <span className={`status-dot${paused ? "" : " status-dot--on"}`} />
        {t(paused ? "common.paused" : "common.active")}
        {paused
          ? <Play size={12} strokeWidth={2} aria-hidden className="status-pill__icon" />
          : <Pause size={12} strokeWidth={2} aria-hidden className="status-pill__icon" />}
      </button>
      <ul className="sidebar__nav">
        {NAV.map(({ id, icon: Icon }) => (
          <li key={id}>
            <button
              type="button"
              className={`nav-item${page === id ? " nav-item--active" : ""}`}
              aria-current={page === id ? "page" : undefined}
              onClick={() => onPage(id)}
            >
              <Icon size={18} strokeWidth={1.5} aria-hidden />
              {t(`settings.nav.${id}`)}
            </button>
          </li>
        ))}
      </ul>
      <div className="sidebar__version">
        {t("common.version")} {version}
      </div>
    </nav>
  );
}
