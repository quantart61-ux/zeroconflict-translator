// Mirrors of the Rust IPC types (serde names).

/** Languages translated between (mirrors Rust `Lang`). */
export type Lang =
  | "vi" | "en" | "zh-CN" | "zh-TW" | "ko" | "ja" | "th" | "id" | "ru" | "es" | "pt" | "fr" | "de" | "tr" | "it";
/** Language of the app's own words (mirrors Rust `UiLang`): the same fifteen. */
export type UiLang = Lang;
/** Interface languages in the order the picker lists them. */
export const UI_LANGS: UiLang[] = [
  "vi", "en", "zh-CN", "zh-TW", "ko", "ja", "th", "id", "ru", "es", "pt", "fr", "de", "tr", "it",
];
export const ALL_LANGS: Lang[] = [
  "zh-CN", "zh-TW", "ko", "en", "vi", "ja", "th", "id", "ru", "es", "pt", "fr", "de", "tr", "it",
];

/** BCP 47 locale for dates and times in each interface language. */
export const LOCALE: Record<UiLang, string> = {
  vi: "vi-VN", en: "en-US", "zh-CN": "zh-CN", "zh-TW": "zh-TW", ko: "ko-KR", ja: "ja-JP", th: "th-TH",
  id: "id-ID", ru: "ru-RU", es: "es-ES", pt: "pt-BR", fr: "fr-FR", de: "de-DE", tr: "tr-TR", it: "it-IT",
};

/** How people type each language (mirrors Rust `Lang::input`). Direct typing
 * reads raw keys below any Windows input method, so it only works where the
 * app turns plain keys into the language itself (Vietnamese Telex/VNI). */
export type LangInput = "app_converts" | "plain_keys" | "windows_ime";
export const LANG_INPUT: Record<Lang, LangInput> = {
  vi: "app_converts",
  en: "plain_keys",
  "zh-CN": "windows_ime",
  "zh-TW": "windows_ime",
  ko: "windows_ime",
  ja: "windows_ime",
  th: "plain_keys",
  id: "plain_keys",
  ru: "plain_keys",
  es: "plain_keys",
  pt: "plain_keys",
  fr: "plain_keys",
  de: "plain_keys",
  tr: "plain_keys",
  it: "plain_keys",
};
/** i18n key of "how you type this language". */
export const inputHintKey = (l: Lang): string =>
  `settings.lang.input.${LANG_INPUT[l] === "plain_keys" && l !== "en" ? "plain" : l}`;
export const directTypingSupported = (l: Lang): boolean => LANG_INPUT[l] === "app_converts";
export type TriggerMode = "double_copy" | "single_copy";
export type TypingMethod = "telex" | "vni";
export type ToastCorner = "top-left" | "top-right" | "bottom-left" | "bottom-right";
export interface ToastPoint {
  x_pct: number;
  y_pct: number;
}
/** Longest game name kept (mirrors `MAX_GAME_NAME`). */
export const MAX_GAME_NAME = 40;
export type ProviderKind = "gemini" | "openai_compatible" | "google_cloud" | "deepl" | "mock";
export const PROVIDERS: ProviderKind[] = ["gemini", "openai_compatible", "google_cloud", "deepl", "mock"];

/** Up to 5 API connections, tried in order (mirrors `MAX_CONNECTIONS`). */
export const MAX_CONNECTIONS = 5;

/** One API connection. Its key lives in the DPAPI store under `id`, never here. */
export interface Connection {
  id: string;
  kind: ProviderKind;
  label: string;
  model: string;
  endpoint: string;
  enabled: boolean;
  /** Lines per day the key allows; 0 = unknown / unlimited. */
  daily_limit: number;
}

export interface UsageView {
  used: number;
  remaining: number | null;
  limit: number;
  /** Next daily refill (UTC ms). */
  resetsAtMs: number;
}

export interface ConnectionState {
  hasKey: boolean;
  /** Works without a key (gateway on this PC). */
  keyOptional: boolean;
  health: HealthStatus;
  usage: UsageView;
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
  /** Empty = unassigned. */
  hotkey_pin_toast: string;
  toast_motion: ToastMotion;
  /** Empty = unassigned. */
  hotkey_region: string;
  /** Empty = unassigned. */
  hotkey_region_pick: string;
  region: ScreenRegion | null;
  toast_corner: ToastCorner;
  /** Spot the user picked (percent of the screen); null = use `toast_corner`. */
  toast_custom: ToastPoint | null;
  toast_opacity: number;
  toast_font_size: number;
  toast_margin_pct: number;
  toast_max_chars: number;
  strip_chat_prefix: boolean;
  auto_paste_enabled: boolean;
  /** Game being played, given to the translator as context. */
  game_name: string;
  /** Show what a sent message says, translated back. */
  back_translate: boolean;
  /** Reply in the language of the last message read. */
  reply_follows_sender: boolean;
  fast_translate: boolean;
  ai_refine: boolean;
  live_ai: boolean;
  direct_typing: boolean;
  typing_method: TypingMethod;
  connections: Connection[];
  disclaimer_accepted: boolean;
  launch_at_startup: boolean;
}

export interface HotkeyReport {
  quickInput: string | null;
  togglePause: string | null;
  pinToast: string | null;
  region: string | null;
  regionPick: string | null;
}

/** Service status shown in the tray and Settings (`health.*` i18n codes). */
export interface HealthStatus {
  level: "ok" | "warning" | "error";
  code: string | null;
  detail: string | null;
}

export interface SettingsView {
  settings: Settings;
  /** Live state by connection id. */
  connections: Record<string, ConnectionState>;
  paused: boolean;
  version: string;
  hotkeys: HotkeyReport;
  health: HealthStatus;
  directTyping: DirectTypingStatus;
}

/** The direct-typing helper process. */
export interface DirectTypingStatus {
  running: boolean;
  /** Why it is not running although the setting is on (error code). */
  error: string | null;
}

export interface HotkeyCheck {
  normalized: string | null;
  error: "empty" | "no_modifier" | "unknown_key" | "duplicate_key" | null;
  warning: "system_reserved" | "editing_shortcut" | null;
}

export type ToastKind = "translation" | "sent" | "error" | "preview" | "pending";
export type ToastMotion = "anchored" | "follow";

export interface ScreenRegion {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Region picker open data (from the region:open event or region_state). */
export interface RegionOpen {
  /** Echoed back in region_ready. */
  session: number;
  uiLang: UiLang;
  /** Saved region on this monitor (CSS px): x, y, w, h. */
  current: [number, number, number, number] | null;
}

export interface CardBox {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface ToastPayload {
  id: number;
  kind: ToastKind;
  sourceBadge: string;
  targetBadge: string;
  text: string;
  /** `sent`: the message translated back into the user's language. */
  subtext: string | null;
  provider: string;
  errorCode: string | null;
  errorDetail: string | null;
  durationMs: number;
  /** A newer copy is still being translated. */
  busy: boolean;
  fontSize: number;
  opacity: number;
  corner: ToastCorner;
  /** The popup follows the cursor: cards sit at the window's top-left. */
  follow: boolean;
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
  /** `sent`: translated and copied. `read`: a pasted message, shown in the user's language. */
  mode: "sent" | "read";
  translated: string;
  sourceBadge: string;
  targetBadge: string;
  /** Target for the next message (after `read`, possibly the sender's language). */
  targetLang: Lang;
  /** Sent from the offline lexicon, without an API call. */
  offline: boolean;
}

/** Instant offline translation shown while typing in the bar. */
export interface FastView {
  /** The English sentence Enter would send. */
  text: string;
  /** Words the lexicon does not know. */
  unknown: string[];
  /** Every word known: Enter sends `text` with no API call. */
  complete: boolean;
  /** Name of the game whose own words were used (window behind the bar). */
  game: string | null;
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
  ja: "JA", th: "TH", id: "ID", ru: "RU", es: "ES", pt: "PT", fr: "FR", de: "DE", tr: "TR", it: "IT",
};

export function asCmdError(e: unknown): CmdError {
  if (e && typeof e === "object" && "code" in e && typeof (e as CmdError).code === "string") {
    const ce = e as CmdError;
    return { code: ce.code, detail: ce.detail ?? null };
  }
  return { code: "unknown", detail: null };
}

/** Result of a connection's "Test" button. */
export interface TestResult {
  text: string;
  /** How long the sample took, in ms. */
  ms: number;
  /** An AI connection too slow for chat: show the fast-model tip. */
  slow: boolean;
}
