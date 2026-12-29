<!-- Cài đặt của Truyện, khối Bộ danh sách (phiếu P-B78, A22 mục 3). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ApplyDialog from "./ApplyDialog.svelte";
  import ConvertDialog from "./ConvertDialog.svelte";
  import type {
    ApplyMode,
    ApplyPreview,
    ListChange,
    ListCode,
    ListsView,
  } from "./lists";
  import ListSet from "./ListSet.svelte";
  import SettingRow from "./SettingRow.svelte";

  interface Props {
    title: string;
    mode: "reference" | "own";
    lists: ListsView;
    // Kết quả nếu áp bộ của Thư viện; rỗng khi Truyện đang Tham chiếu và không có mục trùng tên để nối.
    preview: ApplyPreview | null;
    disabled?: boolean;
    onchange: (list: ListCode, change: ListChange) => void;
    onapply: (mode: ApplyMode) => void;
    onconvert: () => void;
  }

  let {
    title,
    mode,
    lists,
    preview,
    disabled = false,
    onchange,
    onapply,
    onconvert,
  }: Props = $props();

  let dialog = $state<"apply" | "convert" | null>(null);
  let applySlot: HTMLElement;

  async function converted(confirmed: boolean): Promise<void> {
    dialog = null;
    if (!confirmed) return;
    onconvert();
    await tick();
    // Nút vừa bấm không còn khi Truyện đã có Bản riêng.
    applySlot.querySelector("button")?.focus();
  }

  function applied(chosen: ApplyMode | null): void {
    dialog = null;
    if (chosen) onapply(chosen);
  }
</script>

<p class="crumb">{t("settings_writing.path.story", { story: title })}</p>
<h2>{t("settings_writing.story.title")}</h2>
<section>
  <h3>{t("settings_writing.story.lists")}</h3>
  <SettingRow
    label={t("settings_writing.story.label")}
    description={t(`settings_writing.story.${mode}_text`)}
  >
    <span class="mode" data-mode={mode}>
      {t(`settings_writing.story.${mode}`)}
    </span>
    {#if mode === "reference"}
      <Button
        label={t("settings_writing.story.convert")}
        {disabled}
        onclick={() => (dialog = "convert")}
      />
    {/if}
    <span bind:this={applySlot}>
      <Button
        label={t("settings_writing.story.apply")}
        {disabled}
        onclick={() => (dialog = "apply")}
      />
    </span>
  </SettingRow>
  <ListSet
    {lists}
    references={null}
    readonly={mode === "reference"}
    {disabled}
    crumb={(list: string) =>
      t("settings_writing.path.story_list", { story: title, list })}
    {onchange}
  />
</section>

{#if dialog === "convert" && preview}
  <!-- Có mục riêng trùng tên với Thư viện: cho thấy mục nào sẽ nối trước khi chuyển. -->
  <ApplyDialog
    crumb={t("settings_writing.path.story_lists", { story: title })}
    current={mode}
    {preview}
    converting
    onclosed={(chosen: ApplyMode | null) => void converted(chosen !== null)}
  />
{:else if dialog === "apply"}
  <ApplyDialog
    crumb={t("settings_writing.path.story", { story: title })}
    current={mode}
    {preview}
    onclosed={applied}
  />
{:else if dialog === "convert"}
  <ConvertDialog
    crumb={t("settings_writing.path.story_lists", { story: title })}
    onclosed={(confirmed: boolean) => void converted(confirmed)}
  />
{/if}

<style>
  .crumb {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-page-title) - var(--space-3) / 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.15;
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

  .mode {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
