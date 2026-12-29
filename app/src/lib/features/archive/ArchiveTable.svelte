<!-- Khung bảng của trang Lưu trữ: hàng tiêu đề và danh sách (phiếu P-B80, tách ở P-E20; A20 `.lr`). Dùng chung cho
     màn thật và màn mẫu. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";

  interface Props {
    list?: HTMLUListElement;
    // Các hàng, mỗi hàng là một `ArchiveRowItem`.
    children: Snippet;
  }

  let { list = $bindable(), children }: Props = $props();
</script>

<div class="table">
  <div class="head" aria-hidden="true">
    <span></span>
    <span>{t("archive.list.column.name")}</span>
    <span>{t("archive.list.column.kind")}</span>
    <span>{t("archive.list.column.place")}</span>
    <span>{t("archive.list.column.day")}</span>
    <span></span>
  </div>
  <ul aria-label={t("archive.list.rows")} bind:this={list}>
    {@render children()}
  </ul>
</div>

<style>
  .table {
    /* A20 `.lr`: biểu tượng, Tên, Loại, Vị trí cũ, Ngày lưu trữ, Thao tác. */
    --archive-columns: calc(var(--space-6) + var(--space-2)) minmax(0, 1fr)
      calc(var(--space-7) * 2 + var(--space-4)) minmax(0, 0.9fr)
      calc(var(--space-7) * 2) calc(var(--space-7) * 5);
  }

  .head {
    display: grid;
    grid-template-columns: var(--archive-columns);
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
