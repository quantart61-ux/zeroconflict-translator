import { Select } from "../../../components/Select";
import { UI_LANGS, type UiLang } from "../../../lib/types";
import type { PageProps } from "./types";

/** Each language is named in its own script (`langs.*` is the same in every
 * dictionary), so someone who cannot read the current interface still finds theirs. */
export function UiLangSelect({ t, view, update }: Pick<PageProps, "t" | "view" | "update">) {
  return (
    <Select<UiLang> label={t("settings.lang.uiLang")} value={view.settings.ui_lang}
      options={UI_LANGS.map((l) => ({ value: l, label: t(`langs.${l}`) }))}
      onChange={(v) => void update({ ui_lang: v })} />
  );
}
