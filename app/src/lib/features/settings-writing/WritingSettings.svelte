<!-- Nhóm Soạn thảo của Cài đặt (phiếu P-B78, A22 mục 2): Quy ước biên tập, Chữ, Mặc định cho Truyện mới. -->
<script lang="ts">
  import { QUOTE_STYLES } from "../../editor/auto-pair";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import { FONT_CODES, SIZE_CODES, type WritingChoices } from "./choices";
  import type { ListChange, ListCode, ListsView } from "./lists";
  import ListSet from "./ListSet.svelte";
  import SettingRow from "./SettingRow.svelte";

  interface Props {
    choices: WritingChoices;
    lists: ListsView;
    // Số Truyện đang Tham chiếu bộ của Thư viện.
    references: number;
    disabled?: boolean;
    initialList?: ListCode;
    initialQuery?: string;
    focusId?: string | null;
    onchoices: (choices: WritingChoices) => void;
    onchange: (list: ListCode, change: ListChange) => void;
    onroles: () => void;
    onkit: () => void;
  }

  let {
    choices,
    lists,
    references,
    disabled = false,
    initialList,
    initialQuery,
    focusId,
    onchoices,
    onchange,
    onroles,
    onkit,
  }: Props = $props();

  const fonts = $derived(
    FONT_CODES.map((value) => ({
      value,
      label: t(`settings_writing.font.${value}`),
      disabled,
    })),
  );
  const sizes = $derived(
    SIZE_CODES.map((value) => ({
      value,
      label: t(`settings_writing.size.${value}`),
      disabled,
    })),
  );
  const quoteStyles = $derived(
    QUOTE_STYLES.map((value) => ({
      value,
      label: t(`settings_writing.quote_style.${value}`),
      disabled,
    })),
  );
</script>

<h2>{t("settings_writing.title")}</h2>
<section>
  <h3>{t("settings_writing.convention.title")}</h3>
  <SettingRow
    label={t("settings_writing.convention.roles")}
    description={t("settings_writing.convention.roles_text")}
  >
    <Button
      label={t("settings_writing.convention.roles_open")}
      onclick={onroles}
    />
  </SettingRow>
  <SettingRow
    label={t("settings_writing.convention.highlight")}
    description={t("settings_writing.convention.highlight_text")}
  >
    <Switch
      label={t("settings_writing.convention.highlight")}
      hideLabel
      checked={choices.highlightRoles}
      {disabled}
      onchange={(highlightRoles: boolean) =>
        onchoices({ ...choices, highlightRoles })}
    />
  </SettingRow>
  <SettingRow
    label={t("settings_writing.auto_pair.label")}
    description={t("settings_writing.auto_pair.text")}
  >
    <Switch
      label={t("settings_writing.auto_pair.label")}
      hideLabel
      checked={choices.autoPair}
      {disabled}
      onchange={(autoPair: boolean) => onchoices({ ...choices, autoPair })}
    />
  </SettingRow>
  <SettingRow
    label={t("settings_writing.quote_style.label")}
    description={t("settings_writing.quote_style.text")}
  >
    <SegmentedControl
      label={t("settings_writing.quote_style.label")}
      options={quoteStyles}
      value={choices.quoteStyle}
      onchange={(quoteStyle: WritingChoices["quoteStyle"]) =>
        onchoices({ ...choices, quoteStyle })}
    />
  </SettingRow>
</section>
<section>
  <h3>{t("settings_writing.text.title")}</h3>
  <SettingRow label={t("settings_writing.font.label")}>
    <SegmentedControl
      label={t("settings_writing.font.label")}
      options={fonts}
      value={choices.font}
      onchange={(font: WritingChoices["font"]) =>
        onchoices({ ...choices, font })}
    />
  </SettingRow>
  <SettingRow label={t("settings_writing.size.label")}>
    <SegmentedControl
      label={t("settings_writing.size.label")}
      options={sizes}
      value={choices.size}
      onchange={(size: WritingChoices["size"]) =>
        onchoices({ ...choices, size })}
    />
  </SettingRow>
</section>
<h2 class="part">{t("settings_writing.defaults.title")}</h2>
<p class="lead">{t("settings_writing.defaults.lead")}</p>
<section>
  <h3>{t("settings_writing.defaults.lists")}</h3>
  <ListSet
    {lists}
    {references}
    {disabled}
    {initialList}
    {initialQuery}
    {focusId}
    crumb={(list: string) => t("settings_writing.path.library", { list })}
    {onchange}
  />
</section>
<section>
  <h3>{t("settings_writing.kit.title")}</h3>
  <SettingRow
    label={t("settings_writing.kit.tune")}
    description={t("settings_writing.kit.text")}
  >
    <Button label={t("settings_writing.kit.open")} onclick={onkit} />
  </SettingRow>
</section>

<style>
  h2 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-page-title) - var(--space-3) / 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.15;
  }

  .part {
    margin-block-start: var(--space-6);
    font-size: var(--space-5);
  }

  .lead {
    max-inline-size: calc(10 * var(--space-8));
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  section {
    margin-block-start: var(--space-5);
  }

  h3 {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }
</style>
