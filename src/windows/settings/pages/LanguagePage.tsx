import { Card, Field } from "../../../components/Card";
import { Segmented } from "../../../components/Segmented";
import { Select } from "../../../components/Select";
import { UiLangSelect } from "./UiLangSelect";
import { Slider } from "../../../components/Slider";
import { Toggle } from "../../../components/Toggle";
import { ALL_LANGS, LANG_BADGE, MAX_GAME_NAME, directTypingSupported, inputHintKey } from "../../../lib/types";
import type { Lang, TriggerMode } from "../../../lib/types";
import { HotkeyField } from "../HotkeyField";
import { CommitInput } from "./CommitInput";
import { DirectTypingCard } from "./DirectTypingCard";
import type { PageProps } from "./types";

export function LanguagePage({ t, view, update }: PageProps) {
  const s = view.settings;
  const langOpts = ALL_LANGS.map((l) => ({ value: l, label: `${t(`langs.${l}`)} · ${LANG_BADGE[l]}` }));
  const targetOpts = langOpts.filter((o) => o.value !== s.native_lang);

  const toggleEnabled = (l: Lang) => {
    const has = s.enabled_target_langs.includes(l);
    const next = has ? s.enabled_target_langs.filter((x) => x !== l) : [...s.enabled_target_langs, l];
    // Keep at least one usable target.
    if (next.filter((x) => x !== s.native_lang).length === 0) return;
    void update({ enabled_target_langs: next });
  };

  return (
    <>
      <Card title={t("settings.lang.sectionLanguages")}>
        <Field label={t("settings.lang.native")}
          hint={`${t("settings.lang.nativeHint")} ${t(inputHintKey(s.native_lang))}`}>
          <Select label={t("settings.lang.native")} value={s.native_lang} options={langOpts}
            onChange={(v) => void update({ native_lang: v })} />
        </Field>
        <Field label={t("settings.lang.target")} hint={t("settings.lang.targetHint")}>
          <Select label={t("settings.lang.target")} value={s.target_lang} options={targetOpts}
            onChange={(v) => void update({ target_lang: v })} />
        </Field>
        <Field label={t("settings.lang.enabledTargets")} stack>
          <div className="chip-row" role="group" aria-label={t("settings.lang.enabledTargets")}>
            {ALL_LANGS.filter((l) => l !== s.native_lang).map((l) => (
              <button key={l} type="button" className="chip" aria-pressed={s.enabled_target_langs.includes(l)}
                onClick={() => toggleEnabled(l)}>
                {LANG_BADGE[l]}
              </button>
            ))}
          </div>
        </Field>
        <Field label={t("settings.lang.uiLang")}>
          <UiLangSelect t={t} view={view} update={update} />
        </Field>
      </Card>

      <Card title={t("settings.lang.sectionSmart")}>
        <Field label={t("settings.lang.game")} hint={t("settings.lang.gameHint")}>
          <CommitInput value={s.game_name} label={t("settings.lang.game")} placeholder={t("settings.lang.gamePlaceholder")}
            maxLength={MAX_GAME_NAME} autoCommitMs={800} onCommit={(v) => void update({ game_name: v })} />
        </Field>
        <Field label={t("settings.lang.replyFollows")} hint={t("settings.lang.replyFollowsHint")}>
          <Toggle label={t("settings.lang.replyFollows")} checked={s.reply_follows_sender}
            onChange={(v) => void update({ reply_follows_sender: v })} />
        </Field>
        {/* The offline word list is Vietnamese -> English only (fast_tier::supports). */}
        {s.native_lang === "vi" && (
          <>
            <Field label={t("settings.lang.fastTranslate")} hint={t("settings.lang.fastTranslateHint")}>
              <Toggle label={t("settings.lang.fastTranslate")} checked={s.fast_translate}
                onChange={(v) => void update({ fast_translate: v })} />
            </Field>
            <Field label={t("settings.lang.aiRefine")} hint={t("settings.lang.aiRefineHint")}>
              <Toggle label={t("settings.lang.aiRefine")} checked={s.ai_refine}
                onChange={(v) => void update({ ai_refine: v })} />
            </Field>
          </>
        )}
        <Field label={t("settings.lang.backTranslate")} hint={t("settings.lang.backTranslateHint")}>
          <Toggle label={t("settings.lang.backTranslate")} checked={s.back_translate}
            onChange={(v) => void update({ back_translate: v })} />
        </Field>
      </Card>

      {directTypingSupported(s.native_lang)
        ? <DirectTypingCard t={t} view={view} update={update} />
        : (
          <Card title={t("settings.lang.sectionDirect")}
            desc={t("settings.lang.directOnlyVi", { hotkey: s.hotkey_quick_input })}>{null}</Card>
        )}

      <Card title={t("settings.lang.sectionTrigger")} desc={t("settings.lang.triggerHint")}>
        <Field label={t("settings.lang.triggerMode")}>
          <Segmented<TriggerMode> label={t("settings.lang.triggerMode")} value={s.trigger_mode}
            options={[
              { value: "double_copy", label: t("settings.lang.doubleCopy") },
              { value: "single_copy", label: t("settings.lang.singleCopy") },
            ]}
            onChange={(v) => void update({ trigger_mode: v })} />
        </Field>
        {s.trigger_mode === "double_copy" && (
          <Field label={t("settings.lang.doubleCopyWindow")}>
            <Slider label={t("settings.lang.doubleCopyWindow")} value={s.double_copy_window_ms} min={250} max={1000}
              step={50} format={(v) => `${v} ms`} onCommit={(v) => void update({ double_copy_window_ms: v })} />
          </Field>
        )}
        <Field label={t("settings.lang.stripPrefix")} hint={t("settings.lang.stripPrefixHint")}>
          <Toggle label={t("settings.lang.stripPrefix")} checked={s.strip_chat_prefix}
            onChange={(v) => void update({ strip_chat_prefix: v })} />
        </Field>
      </Card>

      <Card title={t("settings.lang.sectionHotkeys")}>
        <Field label={t("settings.lang.hotkeyQuick")}>
          <HotkeyField t={t} label={t("settings.lang.hotkeyQuick")} value={s.hotkey_quick_input}
            backendError={view.hotkeys.quickInput} onChange={(v) => void update({ hotkey_quick_input: v })} />
        </Field>
        <Field label={t("settings.lang.hotkeyPause")}>
          <HotkeyField t={t} label={t("settings.lang.hotkeyPause")} value={s.hotkey_toggle_pause} allowUnset
            backendError={view.hotkeys.togglePause} onChange={(v) => void update({ hotkey_toggle_pause: v })} />
        </Field>
        <Field label={t("settings.lang.launchAtStartup")} hint={t("settings.lang.launchAtStartupHint")}>
          <Toggle label={t("settings.lang.launchAtStartup")} checked={s.launch_at_startup}
            onChange={(v) => void update({ launch_at_startup: v })} />
        </Field>
      </Card>
    </>
  );
}
