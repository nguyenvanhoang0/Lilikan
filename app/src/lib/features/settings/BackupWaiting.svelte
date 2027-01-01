<!-- Khung chờ của thẻ và bảng sao lưu lúc đọc lần đầu (phiếu P-F42, Phần 2 hàng 6): chiếm đúng chỗ của nội dung thật
     để phần dưới trang không nhảy. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import CoverageRow from "./CoverageRow.svelte";
  import { STORIES_SHOWN } from "./scope-rows";

  interface Props {
    // Số Truyện đã biết của Thư viện.
    stories: number;
  }

  let { stories }: Props = $props();

  // Bảng hiện Toàn Thư viện và tối đa năm Truyện, như `rowsInShort`.
  const rows = $derived(1 + Math.min(stories, STORIES_SHOWN));
</script>

<div data-backup-waiting aria-busy="true">
  <span class="text" role="status">{t("settings.backup.reading")}</span>
  <div class="card" aria-hidden="true"></div>
  <div class="table" aria-hidden="true">
    <CoverageRow />
    {#each Array.from({ length: rows }).keys() as index (index)}
      <CoverageRow><span class="bar"></span></CoverageRow>
    {/each}
  </div>
  {#if stories > STORIES_SHOWN}
    <!-- Chỗ của nút «Xem cả»: chưa hiện và chưa bấm được. -->
    <div class="more">
      <Button label={t("settings.backup.show_all", { count: stories })} />
    </div>
  {/if}
</div>

<style>
  .text {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  /* Cao đúng như `.backup-card` của `SettingsPage`: ba dòng chữ, cùng lề và viền. */
  .card {
    block-size: calc(3 * var(--line-height-body));
    padding-block: calc(var(--space-3) + var(--space-1) / 2);
    margin-block-start: var(--space-2);
    border: var(--selected-ring-width) solid var(--color-line);
    border-radius: var(--space-3);
    background: var(--color-paper);
  }
  .table {
    margin-block-start: var(--space-3);
  }
  .bar {
    inline-size: 40%;
    block-size: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-line);
  }
  .more {
    margin-block-start: var(--space-2);
    visibility: hidden;
  }
</style>
