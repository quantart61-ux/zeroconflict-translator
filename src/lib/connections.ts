// Connection presets and helpers for the "API connections" list.
import type { Connection, ProviderKind, UiLang } from "./types";
import { LOCALE } from "./types";

export const DEFAULT_GEMINI_MODEL = "gemini-flash-lite-latest";
export const DEFAULT_OPENAI_ENDPOINT = "https://api.openai.com/v1";
/** OmniRoute's default local OpenAI-compatible endpoint. */
export const OMNIROUTE_ENDPOINT = "http://localhost:20128/v1";

export type PresetId = "gemini" | "omniroute" | "openrouter" | "openai" | "deepl" | "google_cloud" | "mock";
export const PRESETS: PresetId[] = ["gemini", "omniroute", "openrouter", "openai", "deepl", "google_cloud", "mock"];

interface PresetDef {
  kind: ProviderKind;
  label: string;
  endpoint?: string;
  dailyLimit: number;
}

const PRESET_DEFS: Record<PresetId, PresetDef> = {
  gemini: { kind: "gemini", label: "Gemini", dailyLimit: 500 },
  omniroute: { kind: "openai_compatible", label: "OmniRoute", endpoint: OMNIROUTE_ENDPOINT, dailyLimit: 0 },
  openrouter: { kind: "openai_compatible", label: "OpenRouter", endpoint: "https://openrouter.ai/api/v1", dailyLimit: 0 },
  openai: { kind: "openai_compatible", label: "OpenAI-compatible", endpoint: DEFAULT_OPENAI_ENDPOINT, dailyLimit: 0 },
  deepl: { kind: "deepl", label: "DeepL", dailyLimit: 0 },
  google_cloud: { kind: "google_cloud", label: "Google Cloud", dailyLimit: 0 },
  mock: { kind: "mock", label: "Mock", dailyLimit: 0 },
};

/** Defaults for a connection of `kind` (model, endpoint, daily limit). */
export function withKind(c: Connection, kind: ProviderKind): Connection {
  return {
    ...c,
    kind,
    model: kind === "gemini" ? DEFAULT_GEMINI_MODEL : "",
    endpoint: kind === "openai_compatible" ? DEFAULT_OPENAI_ENDPOINT : "",
    daily_limit: kind === "gemini" ? 500 : 0,
  };
}

/** A new connection from a preset, with an id and name not used yet. */
export function fromPreset(preset: PresetId, existing: Connection[]): Connection {
  const def = PRESET_DEFS[preset];
  const ids = new Set(existing.map((c) => c.id));
  const labels = new Set(existing.map((c) => c.label));
  let id: string = preset;
  let label = def.label;
  for (let n = 2; ids.has(id) || labels.has(label); n++) {
    id = `${preset}_${n}`;
    label = `${def.label} ${n}`;
  }
  const base = withKind({ id, kind: def.kind, label, model: "", endpoint: "", enabled: true, daily_limit: 0 }, def.kind);
  return { ...base, endpoint: def.endpoint ?? base.endpoint, daily_limit: def.dailyLimit };
}

export function isLocalEndpoint(endpoint: string): boolean {
  return /^http:\/\/(localhost|127\.0\.0\.1|\[::1\])(:\d{1,5})?(\/|$)/i.test(endpoint.trim());
}

export function formatClock(ms: number, ui: string): string {
  return new Date(ms).toLocaleTimeString(LOCALE[ui as UiLang] ?? "en-US", { hour: "2-digit", minute: "2-digit" });
}
