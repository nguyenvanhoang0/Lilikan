<!-- Danh sách Chương của trang Truyện và Quyển (phiếu P-B03). Chương có Doc mở vào Studio qua `docHref` (P-B10);
     Chương tạo trước P-A12 chưa có Doc thì chỉ hiện tên. Đổi tên tại dòng bằng bút hoặc F2 (P-B57). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { DocId } from "../../types/gen/DocId";
  import type { OpId } from "../../types/gen/OpId";
  import ChapterName from "./ChapterName.svelte";

  interface Props {
    chapters: readonly Chapter[];
    // Câu khi chưa có Chương, đã dịch.
    empty: string;
    // Địa chỉ Studio của Doc chính của Chương.
    docHref: (docId: DocId) => string;
    readOnly: boolean;
    onrename: (opId: OpId, chapter: Chapter, title: string) => Promise<void>;
  }

  let { chapters, empty, docHref, readOnly, onrename }: Props = $props();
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
        <ChapterName {chapter} {docHref} {readOnly} {onrename} />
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
