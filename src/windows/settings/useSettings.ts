import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ipc } from "../../lib/ipc";
import { asCmdError } from "../../lib/types";
import type { CmdError, Settings, SettingsView } from "../../lib/types";

export type SaveState = "idle" | "saving" | "saved" | "error";

/** Settings view + optimistic autosave. Every change is persisted immediately. */
export function useSettings() {
  const [view, setView] = useState<SettingsView | null>(null);
  const [loadError, setLoadError] = useState(false);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [saveError, setSaveError] = useState<CmdError | null>(null);
  const viewRef = useRef<SettingsView | null>(null);
  const savedTimer = useRef<number | undefined>(undefined);
  /** Bumped per save: only the newest save's response may update the UI. */
  const revision = useRef(0);

  const apply = useCallback((v: SettingsView) => {
    viewRef.current = v;
    setView(v);
  }, []);

  const reload = useCallback(() => {
    setLoadError(false);
    ipc
      .getSettingsView()
      .then(apply)
      .catch(() => setLoadError(true));
  }, [apply]);

  useEffect(() => {
    reload();
    const off = getCurrentWebviewWindow().listen<SettingsView>("settings:changed", (ev) => apply(ev.payload));
    return () => {
      void off.then((f) => f());
    };
  }, [reload, apply]);

  const update = useCallback(
    async (patch: Partial<Settings>) => {
      const cur = viewRef.current;
      if (!cur) return;
      const rev = ++revision.current;
      const next: Settings = { ...cur.settings, ...patch };
      apply({ ...cur, settings: next });
      setSaveState("saving");
      setSaveError(null);
      window.clearTimeout(savedTimer.current);
      try {
        const saved = await ipc.saveSettings(next);
        if (rev !== revision.current) return; // an older save finished late: ignore it
        apply(saved);
        setSaveState("saved");
        savedTimer.current = window.setTimeout(() => setSaveState("idle"), 1500);
      } catch (e) {
        if (rev !== revision.current) return;
        setSaveError(asCmdError(e));
        setSaveState("error");
        reload(); // show what is actually stored
      }
    },
    [apply, reload],
  );

  return { view, apply, update, saveState, saveError, loadError, reload };
}
