// Mirrors of the Rust IPC types (serde names).

export type Lang = "vi" | "en" | "zh-CN" | "zh-TW" | "ko";
export const ALL_LANGS: Lang[] = ["zh-CN", "zh-TW", "ko", "en", "vi"];

export type UiLang = "vi" | "en";
export type TriggerMode = "double_copy" | "single_copy";
export type ToastCorner = "top-left" | "top-right" | "bottom-left" | "bottom-right";
export type ProviderKind = "gemini" | "openai_compatible" | "google_cloud" | "deepl" | "mock";
export const PROVIDERS: ProviderKind[] = ["gemini", "openai_compatible", "google_cloud", "deepl", "mock"];

export interface ProviderModels {
  gemini_model: string;
  openai_endpoint: string;
  openai_model: string;
}

export interface Settings {
  ui_lang: UiLang;
  native_lang: Lang;
  target_lang: Lang;
  enabled_target_langs: Lang[];
  trigger_mode: TriggerMode;
  double_copy_window_ms: number;
  hotkey_quick_input: string;
  hotkey_toggle_pause: string;
  toast_corner: ToastCorner;
  toast_opacity: number;
  toast_font_size: number;
  toast_margin_pct: number;
  toast_max_chars: number;
  strip_chat_prefix: boolean;
  auto_paste_enabled: boolean;
  active_provider: ProviderKind;
  provider_models: ProviderModels;
  disclaimer_accepted: boolean;
  launch_at_startup: boolean;
}

export interface HotkeyReport {
  quickInput: string | null;
  togglePause: string | null;
}

/** Service status shown in the tray and Settings (`health.*` i18n codes). */
export interface HealthStatus {
  level: "ok" | "warning" | "error";
  code: string | null;
  detail: string | null;
}

export interface SettingsView {
  settings: Settings;
  keyStatus: Record<string, boolean>;
  paused: boolean;
  version: string;
  hotkeys: HotkeyReport;
  health: HealthStatus;
}

export interface HotkeyCheck {
  normalized: string | null;
  error: "empty" | "no_modifier" | "unknown_key" | "duplicate_key" | null;
  warning: "system_reserved" | "editing_shortcut" | null;
}

export type ToastKind = "translation" | "error" | "preview";

export interface ToastPayload {
  id: number;
  kind: ToastKind;
  sourceBadge: string;
  targetBadge: string;
  text: string;
  provider: string;
  errorCode: string | null;
  errorDetail: string | null;
  durationMs: number;
  fontSize: number;
  opacity: number;
  corner: ToastCorner;
  uiLang: UiLang;
}

export interface QuickInputState {
  nativeLang: Lang;
  targetLang: Lang;
  cycle: Lang[];
  uiLang: UiLang;
  /** Backend session id of the current opening of the bar. */
  session: number;
}

export interface SubmitResult {
  translated: string;
  targetBadge: string;
}

/** Error shape returned by every command. */
export interface CmdError {
  code: string;
  detail: string | null;
}

export const LANG_BADGE: Record<Lang, string> = {
  vi: "VI",
  en: "EN",
  "zh-CN": "ZH-CN",
  "zh-TW": "ZH-TW",
  ko: "KO",
};

export function asCmdError(e: unknown): CmdError {
  if (e && typeof e === "object" && "code" in e && typeof (e as CmdError).code === "string") {
    const ce = e as CmdError;
    return { code: ce.code, detail: ce.detail ?? null };
  }
  return { code: "unknown", detail: null };
}
