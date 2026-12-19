import { invoke } from "@tauri-apps/api/core";
import type {
  HotkeyCheck,
  Lang,
  ProviderKind,
  QuickInputState,
  Settings,
  SettingsView,
  SubmitResult,
} from "./types";

// Typed wrappers: one function per backend command. API keys are write-only.

export const ipc = {
  // toast window
  /** `lastId`: newest toast id seen; the backend ignores a stale idle. */
  toastIdle: (lastId: number) => invoke<void>("toast_idle", { lastId }),

  // quick-input window
  quickInputState: () => invoke<QuickInputState>("quick_input_state"),
  quickInputSubmit: (text: string, target: Lang) => invoke<SubmitResult>("quick_input_submit", { text, target }),
  /** `session` from the open payload: a late call from an older session is ignored. */
  quickInputFinish: (session: number) => invoke<void>("quick_input_finish", { session }),
  quickInputCancel: (session: number, draft: string) => invoke<void>("quick_input_cancel", { session, draft }),
  quickInputRecall: () => invoke<string | null>("quick_input_recall"),
  quickInputSetTarget: (target: Lang) => invoke<void>("quick_input_set_target", { target }),

  // settings window
  getSettingsView: () => invoke<SettingsView>("get_settings_view"),
  saveSettings: (settings: Settings) => invoke<SettingsView>("save_settings", { settings }),
  checkHotkey: (hotkey: string) => invoke<HotkeyCheck>("check_hotkey", { hotkey }),
  setApiKey: (provider: string, key: string) => invoke<Record<string, boolean>>("set_api_key", { provider, key }),
  clearApiKey: (provider: string) => invoke<Record<string, boolean>>("clear_api_key", { provider }),
  testProvider: () => invoke<string>("test_provider"),
  openKeyPage: (provider: ProviderKind) => invoke<void>("open_key_page", { provider }),
  previewToast: () => invoke<void>("preview_toast"),
  acceptDisclaimer: () => invoke<SettingsView>("accept_disclaimer"),
  setPaused: (paused: boolean) => invoke<SettingsView>("set_paused", { paused }),
  clearRamData: () => invoke<void>("clear_ram_data"),
};
