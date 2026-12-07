<!-- Danh sách Chương của trang Truyện và Quyển (phiếu P-B03). Chương có Doc mở vào Studio qua `docHref` (P-B10);
     Chương tạo trước P-A12 chưa có Doc thì chỉ hiện tên. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { DocId } from "../../types/gen/DocId";

  interface Props {
    chapters: readonly Chapter[];
    // Câu khi chưa có Chương, đã dịch.
    empty: string;
    // Địa chỉ Studio của Doc chính của Chương.
    docHref: (docId: DocId) => string;
  }

  let { chapters, empty, docHref }: Props = $props();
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
        {#if chapter.doc_id === null}
          <span>{chapter.title || t("library.chapter.untitled")}</span>
        {:else}
          <a href={docHref(chapter.doc_id)}>
            {chapter.title || t("library.chapter.untitled")}
          </a>
        {/if}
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

  a {
    color: var(--color-accent);
  }

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .number {
    flex: none;
    min-inline-size: calc(var(--space-8) * 1.5);
    color: var(--color-text-muted);
  }
</style>
