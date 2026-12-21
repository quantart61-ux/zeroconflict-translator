import { describe, expect, it } from "vitest";
import { makeT } from "../i18n";
import { ALL_LANGS, LANG_BADGE, inputHintKey, type UiLang } from "./types";

const UI: UiLang[] = ["vi", "en", "zh-CN", "zh-TW", "ko"];

describe("languages", () => {
  it("every language has a name, a badge and a typing hint in every interface language", () => {
    expect(new Set(ALL_LANGS).size).toBe(15);
    for (const ui of UI) {
      const t = makeT(ui);
      for (const l of ALL_LANGS) {
        for (const key of [`langs.${l}`, inputHintKey(l)]) expect(t(key), `${ui} ${key}`).not.toBe(key);
        expect(LANG_BADGE[l]).toBe(l.toUpperCase());
      }
    }
  });
});
