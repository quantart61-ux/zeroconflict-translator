import { useEffect, useMemo, useState } from "react";
import vi from "./vi.json";
import en from "./en.json";
import zhCN from "./zh-CN.json";
import zhTW from "./zh-TW.json";
import ko from "./ko.json";
import type { UiLang } from "../lib/types";

type Dict = { [key: string]: string | Dict };

/** The first five ship inside every window. The ten added later are loaded
 * only by a window whose interface uses them, so the read-only popup stays
 * as small as before (each is a separate file in the build). */
const DICTS: Partial<Record<UiLang, Dict>> = {
  vi: vi as Dict,
  en: en as Dict,
  "zh-CN": zhCN as Dict,
  "zh-TW": zhTW as Dict,
  ko: ko as Dict,
};
const LAZY = import.meta.glob<Dict>(
  ["./ja.json", "./th.json", "./id.json", "./ru.json", "./es.json", "./pt.json", "./fr.json", "./de.json", "./tr.json", "./it.json"],
  { import: "default" },
);

/** Whether the words of `lang` are ready (always true for the first five). */
export function hasDict(lang: UiLang): boolean {
  return DICTS[lang] !== undefined;
}

/** Load the words of `lang` if this window does not have them yet. */
export async function loadDict(lang: UiLang): Promise<void> {
  if (hasDict(lang)) return;
  const load = LAZY[`./${lang}.json`];
  if (load) DICTS[lang] = await load();
}

function lookup(dict: Dict, key: string): string | undefined {
  let node: string | Dict | undefined = dict;
  for (const part of key.split(".")) {
    if (node === undefined || typeof node === "string") return undefined;
    node = node[part];
  }
  return typeof node === "string" ? node : undefined;
}

export type TFunction = (key: string, vars?: Record<string, string | number>) => string;

/** `makeT` for a component: loads the language if needed and redraws once it is in. */
export function useT(lang: UiLang): TFunction {
  const [ready, setReady] = useState(() => hasDict(lang));
  useEffect(() => {
    if (hasDict(lang)) return setReady(true);
    setReady(false);
    let live = true;
    void loadDict(lang).then(() => live && setReady(true));
    return () => { live = false; };
  }, [lang]);
  return useMemo(() => makeT(lang), [lang, ready]);
}

/** Dictionary lookup with `{name}` interpolation (plain text only). A
 * language not loaded yet reads as English for that moment; a missing key
 * falls back to Vietnamese, then to the key itself. */
export function makeT(lang: UiLang): TFunction {
  const dict = DICTS[lang] ?? (en as Dict);
  return (key, vars) => {
    let s = lookup(dict, key) ?? lookup(vi as Dict, key) ?? key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) s = s.split(`{${k}}`).join(String(v));
    }
    return s;
  };
}

/** Localized message for a backend error code (never shows raw server text). */
export function errorMessage(t: TFunction, code: string | null | undefined, detail?: string | null): string {
  const c = code ?? "unknown";
  const msg = t(`errors.${c}`);
  if (msg === `errors.${c}`) return t("errors.unknown");
  if (c === "rate_limited" && detail && /^\d+$/.test(detail)) return t("errors.rate_limited_wait", { secs: detail });
  // Detail = next daily refill (UTC ms), shown in the user's local time.
  if (c === "quota_exhausted" && detail && /^\d{10,}$/.test(detail)) {
    const time = new Date(Number(detail)).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
    return t("errors.quota_exhausted_at", { time });
  }
  if (c === "provider_error") {
    const specific = detail ? t(`errors.provider.${detail}`) : "";
    if (detail && specific !== `errors.provider.${detail}`) return specific;
    return t("errors.provider_error", { code: (detail ?? "unknown").toUpperCase() });
  }
  if (c === "invalid_config" && detail) {
    // Known detail codes get a precise, fixed message; anything else stays generic.
    const specific = t(`errors.config.${detail}`);
    if (specific !== `errors.config.${detail}`) return specific;
  }
  return msg;
}
