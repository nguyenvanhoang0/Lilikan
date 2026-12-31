<!-- Nhóm Soạn thảo của Cài đặt trên kho thật (phiếu P-E57): chỉ những thiết lập đã có nơi lưu.
     Quy ước biên tập và Bộ danh sách còn ở màn mẫu (`WritingSettings.svelte`). -->
<script lang="ts">
  import { QUOTE_STYLES } from "../../editor/auto-pair";
  import { SPELLCHECK_MODES } from "../../editor/typing-settings";
  import { t } from "../../i18n/translate";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { EDITOR_FONT_SIZES, EDITOR_FONTS } from "../../ui/token/appearance";
  import SettingRow from "../settings-general/SettingRow.svelte";
  import {
    CHAPTER_LENGTH,
    isChapterLength,
    type AppearanceValues,
  } from "../settings-general/settings";

  interface Props {
    values: AppearanceValues;
    disabled: boolean;
    onchange: (values: AppearanceValues) => void;
  }

  let { values, disabled, onchange }: Props = $props();

  const set = (change: Partial<AppearanceValues>) =>
    onchange({ ...values, ...change });
  const format = new Intl.NumberFormat("vi");

  // Chữ đang gõ; giá trị đã lưu đổi (kể cả khi lượt ghi hỏng hoàn về) thì ô theo giá trị đó.
  let draft = $derived(String(values.chapterLength));
  let rejected = $state(false);

  // Nhận cả «3.000» vì tác giả quen viết số như vậy.
  function parseLength(text: string): number | null {
    const digits = text.trim();
    if (!/^(\d+|\d{1,3}(\.\d{3})+)$/.test(digits)) return null;
    const value = Number(digits.replaceAll(".", ""));
    return isChapterLength(value) ? value : null;
  }

  function commit() {
    const value = parseLength(draft);
    rejected = value === null;
    if (value === null) return;
    draft = String(value);
    if (value !== values.chapterLength) set({ chapterLength: value });
  }
</script>

<p class="lead">{t("settings_writing.live.lead")}</p>
<section class="block">
  <h3>{t("settings_writing.text.title")}</h3>
  <SettingRow
    id="font"
    label={t("settings_writing.font.label")}
    description={t("settings_writing.font.text")}
  >
    <div class:locked={disabled}>
      <SegmentedControl
        label={t("settings_writing.font.label")}
        options={EDITOR_FONTS.map((value) => ({
          value,
          label: t(`settings_writing.font.${value}`),
          disabled,
        }))}
        value={values.font}
        onchange={(font: AppearanceValues["font"]) => set({ font })}
      />
    </div>
  </SettingRow>
  <SettingRow
    id="font_size"
    label={t("settings_writing.size.label")}
    description={t("settings_writing.size.text")}
  >
    <Dropdown
      label={t("settings_writing.size.label")}
      options={EDITOR_FONT_SIZES.map((value) => ({
        value,
        label: t(`settings_writing.size.${value}`),
      }))}
      value={values.fontSize}
      {disabled}
      onchange={(value: string) =>
        set({
          fontSize:
            EDITOR_FONT_SIZES.find((size) => size === value) ?? values.fontSize,
        })}
    />
  </SettingRow>
  <p class="sample" lang="vi" data-writing-sample>
    {t("settings_writing.sample.first")}<br />{t(
      "settings_writing.sample.second",
    )}
  </p>
  <SettingRow
    id="spellcheck"
    label={t("settings_writing.spellcheck.label")}
    description={t("settings_writing.spellcheck.text")}
  >
    <div class:locked={disabled}>
      <SegmentedControl
        label={t("settings_writing.spellcheck.label")}
        options={SPELLCHECK_MODES.map((value) => ({
          value,
          label: t(`settings_writing.spellcheck.${value}`),
          disabled,
        }))}
        value={values.spellcheck}
        onchange={(spellcheck: AppearanceValues["spellcheck"]) =>
          set({ spellcheck })}
      />
    </div>
  </SettingRow>
  <SettingRow
    id="auto_pair"
    label={t("settings_writing.auto_pair.label")}
    description={t("settings_writing.auto_pair.text")}
  >
    <Switch
      label={t("settings_writing.auto_pair.label")}
      hideLabel
      checked={values.autoPair}
      {disabled}
      onchange={(autoPair: boolean) => set({ autoPair })}
    />
  </SettingRow>
  <SettingRow
    id="quote_style"
    label={t("settings_writing.quote_style.label")}
    description={t("settings_writing.quote_style.text")}
  >
    <div class:locked={disabled}>
      <SegmentedControl
        label={t("settings_writing.quote_style.label")}
        options={QUOTE_STYLES.map((value) => ({
          value,
          label: t(`settings_writing.quote_style.${value}`),
          disabled,
        }))}
        value={values.quoteStyle}
        onchange={(quoteStyle: AppearanceValues["quoteStyle"]) =>
          set({ quoteStyle })}
      />
    </div>
  </SettingRow>
</section>
<section class="block">
  <h3>{t("settings_writing.chapter.title")}</h3>
  <SettingRow
    id="chapter_length"
    label={t("settings_writing.chapter_length.label")}
    description={t("settings_writing.chapter_length.text")}
  >
    <!-- `change` nổi lên từ ô: rời ô hoặc Enter thì lưu, đang gõ thì chưa. -->
    <div class="length" onchange={commit}>
      <TextField
        label={t("settings_writing.chapter_length.unit")}
        bind:value={draft}
        {disabled}
        error={rejected
          ? t("settings_writing.chapter_length.range", {
              min: format.format(CHAPTER_LENGTH.min),
              max: format.format(CHAPTER_LENGTH.max),
            })
          : undefined}
        oninput={() => (rejected = false)}
      />
    </div>
  </SettingRow>
</section>

<style>
  .lead {
    margin: var(--space-1) 0 0;
    color: var(--color-text-muted);
  }

  .locked {
    opacity: 0.45;
  }

  .sample {
    margin: var(--space-3) 0 var(--space-3) var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-paper);
    background: var(--color-paper);
    font-family: var(--editor-font);
    font-size: var(--editor-font-size);
    line-height: var(--editor-line-height);
    overflow-wrap: break-word;
  }

  .length {
    inline-size: calc(3 * var(--space-8));
  }
</style>
