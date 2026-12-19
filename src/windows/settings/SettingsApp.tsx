import { useEffect, useMemo, useRef, useState } from "react";
import { Check } from "lucide-react";
import { Button } from "../../components/Button";
import { Banner } from "../../components/Card";
import { Spinner } from "../../components/Pill";
import { errorMessage, makeT } from "../../i18n";
import { ipc } from "../../lib/ipc";
import { DisclaimerModal } from "./DisclaimerModal";
import { GuidePage } from "./pages/GuidePage";
import { LanguagePage } from "./pages/LanguagePage";
import { OverlayPage } from "./pages/OverlayPage";
import { ProviderPage } from "./pages/ProviderPage";
import { SecurityPage } from "./pages/SecurityPage";
import { Sidebar } from "./Sidebar";
import type { PageId } from "./Sidebar";
import { useSettings } from "./useSettings";

export function SettingsApp() {
  const { view, apply, update, saveState, saveError, loadError, reload } = useSettings();
  // Opens on the guide: most people open Settings to learn how to use the app.
  const [page, setPage] = useState<PageId>("guide");
  const [showDisclaimer, setShowDisclaimer] = useState(false);
  const [accepting, setAccepting] = useState(false);
  const t = useMemo(() => makeT(view?.settings.ui_lang ?? "vi"), [view?.settings.ui_lang]);

  // First run: with no key the app cannot translate, so open on the key setup page.
  const landed = useRef(false);
  useEffect(() => {
    if (!view || landed.current) return;
    landed.current = true;
    const usable = view.settings.connections.some((c) => c.enabled
      && (c.kind === "mock" || view.connections[c.id]?.hasKey || view.connections[c.id]?.keyOptional));
    if (!usable) setPage("provider");
  }, [view]);

  if (!view) {
    return (
      <div className="center-state">
        {loadError ? (
          <Banner tone="danger" action={<Button onClick={reload}>{t("common.retry")}</Button>}>
            {t("errors.unknown")}
          </Banner>
        ) : (
          <Spinner label={t("common.loading")} />
        )}
      </div>
    );
  }

  const accept = async () => {
    setAccepting(true);
    try {
      apply(await ipc.acceptDisclaimer());
      setShowDisclaimer(false);
    } finally {
      setAccepting(false);
    }
  };

  const togglePause = async () => {
    apply(await ipc.setPaused(!view.paused));
  };

  const props = { t, view, update, apply };
  const health = view.health;
  // Where the user can fix the current problem.
  const healthPage: PageId | null =
    health.code === "hotkey_in_use" ? "langHotkeys"
      : health.code === "clipboard_unavailable" ? null
        : health.code ? "provider" : null;

  return (
    <div className="settings">
      <Sidebar t={t} page={page} onPage={setPage} paused={view.paused} onTogglePause={() => void togglePause()}
        version={view.version} />
      <main className="content">
        <header className="content__header">
          <h1 className="content__title">{t(`settings.nav.${page}`)}</h1>
          <span className={`save-state save-state--${saveState}`} aria-live="polite">
            {saveState === "saving" && <Spinner />}
            {saveState === "saved" && (
              <>
                <Check size={14} strokeWidth={2} aria-hidden />
                {t("common.saved")}
              </>
            )}
            {saveState === "error" && errorMessage(t, saveError?.code ?? "save_failed", saveError?.detail)}
          </span>
        </header>
        <div className="content__body">
          {health.level !== "ok" && health.code && !(health.code === "missing_api_key" && page === "provider") && (
            <Banner tone={health.level === "error" ? "danger" : undefined}
              action={healthPage && healthPage !== page
                ? <Button variant="outline" onClick={() => setPage(healthPage)}>{t(`settings.nav.${healthPage}`)}</Button>
                : undefined}>
              {t(`health.${health.code}`, { detail: health.detail ?? "" })}
            </Banner>
          )}
          {page === "guide" && <GuidePage {...props} onGo={setPage} />}
          {page === "langHotkeys" && <LanguagePage {...props} />}
          {page === "overlay" && <OverlayPage {...props} />}
          {page === "provider" && <ProviderPage {...props} />}
          {page === "security" && <SecurityPage {...props} onShowDisclaimer={() => setShowDisclaimer(true)} />}
        </div>
      </main>
      {(!view.settings.disclaimer_accepted || showDisclaimer) && (
        <DisclaimerModal t={t} onAccept={() => void accept()} busy={accepting} />
      )}
    </div>
  );
}
