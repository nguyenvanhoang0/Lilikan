<!-- Danh sách Chương chỉ đọc của trang Truyện và Quyển (phiếu P-B03). Mở Chương vào Soạn thảo là việc của P-B05. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../samples/workspace";

  interface Props {
    chapters: readonly Chapter[];
    // Câu khi chưa có Chương, đã dịch.
    empty: string;
  }

  let { chapters, empty }: Props = $props();
</script>

{#if chapters.length === 0}
  <p class="empty">{empty}</p>
{:else}
  <ol class="chapters">
    {#each chapters as chapter (chapter.chapter_id)}
      <li>
        <span class="number">
          {chapter.chapter_no === null
            ? t("library.chapter.unnumbered")
            : t("library.chapter.number", { number: chapter.chapter_no })}
        </span>
        <span>{chapter.title}</span>
      </li>
    {/each}
  </ol>
{/if}

<style>
  .empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  .chapters {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chapters li {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-2) 0;
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .number {
    flex: none;
    min-inline-size: calc(var(--space-8) * 1.5);
    color: var(--color-text-muted);
  }
</style>
