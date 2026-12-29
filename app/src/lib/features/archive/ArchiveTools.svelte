<!-- Thanh tìm và lọc của trang Lưu trữ (phiếu P-B80, tách ở P-E20; A20 `.ltool`). Dùng chung cho màn thật và màn mẫu. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    ALL,
    FREE,
    isFiltered,
    NO_FILTER,
    type ArchiveFilter,
    type StoryRef,
  } from "./archive";

  interface Props {
    filter: ArchiveFilter;
    // Loại lọc được, kèm mục «Tất cả»; nhãn đã qua t().
    kindOptions: readonly { readonly value: string; readonly label: string }[];
    stories: readonly StoryRef[];
    // Câu đếm, đã qua t().
    count: string;
    onfilter: (next: Partial<ArchiveFilter>) => void;
  }

  let { filter, kindOptions, stories, count, onfilter }: Props = $props();

  const storyOptions = $derived([
    { value: ALL, label: t("archive.list.all_stories") },
    ...stories.map(({ id, title }) => ({ value: id, label: title })),
    { value: FREE, label: t("archive.list.free") },
  ]);
</script>

<div class="tools">
  <div class="search">
    <TextField
      label={t("archive.list.search")}
      value={filter.query}
      oninput={(query: string) => onfilter({ query })}
    />
  </div>
  <Dropdown
    label={t("archive.list.kind")}
    options={kindOptions}
    value={filter.kind}
    onchange={(kind: string) => onfilter({ kind })}
  />
  <Dropdown
    label={t("archive.list.story")}
    options={storyOptions}
    value={filter.story}
    onchange={(story: string) => onfilter({ story })}
  />
  {#if isFiltered(filter)}
    <Button
      label={t("archive.list.clear")}
      onclick={() => onfilter(NO_FILTER)}
    />
  {/if}
  <span class="count" role="status">{count}</span>
</div>

<style>
  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3);
  }

  /* A20 `.ltool .sbox`: ô tìm 280 px. */
  .search {
    inline-size: calc(var(--space-7) * 6 - var(--space-2));
  }

  .count {
    margin-inline-start: auto;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--control-height);
    font-variant-numeric: tabular-nums;
  }
</style>
