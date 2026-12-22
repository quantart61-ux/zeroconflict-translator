import { invoke } from "@tauri-apps/api/core";
import type {
  CardBox,
  FastView,
  HotkeyCheck,
  Lang,
  ProviderKind,
  QuickInputState,
  RegionOpen,
  Settings,
  SettingsView,
  SubmitResult,
  TestResult,
} from "./types";

// Typed wrappers: one function per backend command. API keys are write-only.

export const ipc = {
  // toast window
  /** `lastId`: newest toast id seen; the backend ignores a stale idle. */
  toastIdle: (lastId: number) => invoke<void>("toast_idle", { lastId }),
  /** Card boxes (CSS px) so the backend knows when the cursor is over one. */
  toastLayout: (cards: CardBox[], pinned: boolean) => invoke<void>("toast_layout", { cards, pinned }),

  // region picker window
  /** The box the user drew, in CSS px of the picker window. */
  regionPick: (x: number, y: number, w: number, h: number) => invoke<void>("region_pick", { x, y, w, h }),
  regionCancel: () => invoke<void>("region_cancel"),
  regionState: () => invoke<RegionOpen | null>("region_state"),
  regionReady: (session: number) => invoke<void>("region_ready", { session }),
  // settings window (region)
  openRegionPicker: () => invoke<void>("open_region_picker"),
  ocrLanguages: () => invoke<Lang[]>("ocr_languages"),

  // quick-input window
  quickInputState: () => invoke<QuickInputState>("quick_input_state"),
  /** `pasted`: the text came in by paste (a pasted message may be someone else's, to read). */
  /** `forceAi`: skip the offline fast tier (Shift+Enter). */
  quickInputSubmit: (text: string, target: Lang, pasted: boolean, forceAi: boolean) =>
    invoke<SubmitResult>("quick_input_submit", { text, target, pasted, forceAi }),
  /** Instant offline translation of the text so far; null when not available. */
  quickInputFast: (text: string, target: Lang) => invoke<FastView | null>("quick_input_fast", { text, target }),
  /** AI sentence for the text so far (after a pause); Enter finds it in the RAM cache. */
  quickInputRefine: (text: string, target: Lang) => invoke<string>("quick_input_refine", { text, target }),
  /** `session` from the open payload: a late call from an older session is ignored. */
  quickInputFinish: (session: number) => invoke<void>("quick_input_finish", { session }),
  quickInputCancel: (session: number, draft: string) => invoke<void>("quick_input_cancel", { session, draft }),
  quickInputRecall: () => invoke<string | null>("quick_input_recall"),
  quickInputSetTarget: (target: Lang) => invoke<void>("quick_input_set_target", { target }),

  // settings window
  getSettingsView: () => invoke<SettingsView>("get_settings_view"),
  saveSettings: (settings: Settings) => invoke<SettingsView>("save_settings", { settings }),
  checkHotkey: (hotkey: string) => invoke<HotkeyCheck>("check_hotkey", { hotkey }),
  setApiKey: (connection: string, key: string) => invoke<SettingsView>("set_api_key", { connection, key }),
  clearApiKey: (connection: string) => invoke<SettingsView>("clear_api_key", { connection }),
  testProvider: (connection: string) => invoke<TestResult>("test_provider", { connection }),
  openKeyPage: (provider: ProviderKind) => invoke<void>("open_key_page", { provider }),
  previewToast: () => invoke<void>("preview_toast"),
  acceptDisclaimer: () => invoke<SettingsView>("accept_disclaimer"),
  setPaused: (paused: boolean) => invoke<SettingsView>("set_paused", { paused }),
  clearRamData: () => invoke<void>("clear_ram_data"),
  /** Copies a support report (codes only, no chat or keys) and returns it. */
  copyDiagnostics: () => invoke<string>("copy_diagnostics"),
};
