import { Select } from "../../../components/Select";
import type { UiLang } from "../../../lib/types";
import type { PageProps } from "./types";

/** Each language is named in its own script, so someone who cannot read the
 * current interface still finds theirs. */
const UI_LANGS: UiLang[] = ["vi", "en", "zh-CN", "zh-TW", "ko"];
const NATIVE_NAME: Record<UiLang, string> = {
  vi: "Tiếng Việt",
  en: "English",
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  ko: "한국어",
};

export function UiLangSelect({ t, view, update }: Pick<PageProps, "t" | "view" | "update">) {
  return (
    <Select<UiLang> label={t("settings.lang.uiLang")} value={view.settings.ui_lang}
      options={UI_LANGS.map((l) => ({ value: l, label: NATIVE_NAME[l] }))}
      onChange={(v) => void update({ ui_lang: v })} />
  );
}
