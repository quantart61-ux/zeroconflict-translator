import { describe, expect, it } from "vitest";
import { hasDict, loadDict, makeT } from "../i18n";
import { ALL_LANGS, LANG_BADGE, UI_LANGS as UI, inputHintKey } from "./types";

describe("languages", () => {
  it("every language has a name, a badge and a typing hint in every interface language", async () => {
    expect(new Set(ALL_LANGS).size).toBe(15);
    expect(UI).toHaveLength(15);
    for (const ui of UI) {
      await loadDict(ui);
      expect(hasDict(ui), ui).toBe(true);
      const t = makeT(ui);
      for (const l of ALL_LANGS) {
        for (const key of [`langs.${l}`, inputHintKey(l)]) expect(t(key), `${ui} ${key}`).not.toBe(key);
        expect(LANG_BADGE[l]).toBe(l.toUpperCase());
      }
    }
  });

  it("a language added later is loaded on demand, and reads as English until then", async () => {
    expect(makeT("en")("tray.quit")).toBe("Quit");
    await loadDict("ja");
    expect(makeT("ja")("tray.quit")).toBe("終了");
    await loadDict("de");
    expect(makeT("de")("settings.title")).toBe("Einstellungen");
  });
});
